use std::{
    collections::HashMap,
    io,
    sync::{
        Arc,
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

use sysinfo::{
    DiskRefreshKind, Disks, MINIMUM_CPU_UPDATE_INTERVAL, Networks, Pid, ProcessRefreshKind,
    ProcessesToUpdate, System,
};

use super::{
    Capacity, Host, Network, ProcessRow, Snapshot, Volume, label,
    network::{Counters, Traffic},
};

const STORAGE_INTERVAL: Duration = Duration::from_secs(5);

pub struct Sampler {
    pub request: SyncSender<bool>,
    pub result: Receiver<io::Result<Snapshot>>,
}

impl Sampler {
    pub fn spawn() -> io::Result<Self> {
        let (request, requests) = mpsc::sync_channel(1);
        let (results, result) = mpsc::sync_channel(1);
        // A slow filesystem query stays off the input thread, including during exit.
        thread::Builder::new()
            .name("flux-metrics".into())
            .spawn(move || {
                let mut collector = match Collector::new() {
                    Ok(collector) => collector,
                    Err(error) => {
                        let _ = results.send(Err(error));
                        return;
                    }
                };
                while let Ok(baseline) = requests.recv() {
                    if results.send(Ok(collector.sample(baseline))).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self { request, result })
    }
}

struct Collector {
    system: System,
    networks: Option<Networks>,
    disks: Option<Disks>,
    traffic: Traffic,
    host: Option<Arc<Host>>,
    volumes: Arc<[Volume]>,
    storage_at: Option<Instant>,
    cpu_at: Option<Instant>,
    processes_at: Option<Instant>,
    previous_processes: HashMap<(Pid, u64), u64>,
    #[cfg(target_os = "macos")]
    process_metadata: super::process_metadata::ProcessMetadata,
}

impl Collector {
    fn new() -> io::Result<Self> {
        Ok(Self {
            system: System::new().map_err(|err| io::Error::other(err.to_string()))?,
            networks: Networks::new().ok(),
            disks: Disks::new().ok(),
            traffic: Traffic::default(),
            host: None,
            volumes: Arc::default(),
            storage_at: None,
            cpu_at: None,
            processes_at: None,
            previous_processes: HashMap::new(),
            #[cfg(target_os = "macos")]
            process_metadata: super::process_metadata::ProcessMetadata::default(),
        })
    }

    fn sample(&mut self, baseline: bool) -> Snapshot {
        let baseline = baseline || self.cpu_at.is_none();
        let previous_cores = self.system.cpus().len();
        if let Some(last) = self.cpu_at {
            let remaining = MINIMUM_CPU_UPDATE_INTERVAL.saturating_sub(last.elapsed());
            if !remaining.is_zero() {
                thread::sleep(remaining);
            }
        }
        self.system.refresh_cpu_usage();
        self.cpu_at = Some(Instant::now());
        let cores: Vec<_> = self
            .system
            .cpus()
            .iter()
            .enumerate()
            .map(|(index, core)| cpu_value(!baseline && index < previous_cores, core.usage()))
            .collect();
        let cpu = cpu_value(
            !baseline && previous_cores > 0 && !cores.is_empty(),
            self.system.global_cpu_usage(),
        );
        let host = self
            .host
            .get_or_insert_with(|| Arc::new(read_host(&self.system)))
            .clone();

        self.system.refresh_memory();
        let memory = Capacity::from_used(self.system.total_memory(), self.system.used_memory());
        let swap = Capacity::new(self.system.total_swap(), self.system.free_swap());
        let network = self.sample_network(baseline);
        let processes = self.sample_processes(baseline);
        if baseline
            || self
                .storage_at
                .is_none_or(|time| time.elapsed() >= STORAGE_INTERVAL)
        {
            self.refresh_volumes();
        }
        Snapshot {
            host,
            uptime_seconds: System::uptime().ok(),
            cpu,
            cores,
            memory,
            swap,
            volumes: self.volumes.clone(),
            network,
            processes,
        }
    }

    fn sample_network(&mut self, baseline: bool) -> Network {
        let Some(networks) = &mut self.networks else {
            return Network::default();
        };
        if baseline {
            self.traffic.reset();
        }
        networks.refresh(true);
        self.traffic.update(
            Instant::now(),
            networks.iter().map(|(name, data)| {
                (
                    name,
                    Counters {
                        received: data.total_received(),
                        sent: data.total_transmitted(),
                        address: data.mac_address(),
                    },
                )
            }),
        )
    }

    fn sample_processes(&mut self, baseline: bool) -> Vec<ProcessRow> {
        let now = Instant::now();
        let elapsed = self
            .processes_at
            .replace(now)
            .map(|then| now.duration_since(then));
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .without_tasks(),
        );
        let processes = self.system.processes();
        #[cfg(target_os = "macos")]
        self.process_metadata.refresh(processes, baseline);
        let rows = processes
            .iter()
            .map(|(&pid, process)| {
                // macOS reports zero RSS when task information is denied.
                let accessible = !cfg!(target_os = "macos") || process.memory() != 0;
                let start = process.start_time();
                let cpu = if accessible && !baseline {
                    self.previous_processes
                        .get(&(pid, start))
                        .zip(elapsed)
                        .and_then(|(&previous, elapsed)| {
                            process_cpu(previous, process.accumulated_cpu_time(), elapsed)
                        })
                } else {
                    None
                };
                #[cfg(target_os = "macos")]
                let (name, status) = self
                    .process_metadata
                    .get(pid, start)
                    .map_or((None, None), |meta| (meta.name.as_deref(), meta.status));
                #[cfg(not(target_os = "macos"))]
                let (name, status) = (None, process_status(process.status()));
                let name =
                    name.map_or_else(|| label(&process.name().to_string_lossy()), str::to_owned);
                ProcessRow::new(
                    pid.as_u32(),
                    start,
                    name,
                    cpu,
                    accessible.then(|| process.memory()),
                    status,
                )
            })
            .collect();
        self.previous_processes.clear();
        self.previous_processes.extend(
            processes
                .iter()
                .filter(|(_, process)| !cfg!(target_os = "macos") || process.memory() != 0)
                .map(|(&pid, process)| {
                    ((pid, process.start_time()), process.accumulated_cpu_time())
                }),
        );
        rows
    }

    fn refresh_volumes(&mut self) {
        let Some(disks) = &mut self.disks else { return };
        disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        let mut volumes: Vec<_> = disks
            .iter()
            .map(|disk| Volume {
                name: label(&disk.name().to_string_lossy()),
                mount: label(&disk.mount_point().to_string_lossy()),
                capacity: Capacity::new(disk.total_space(), disk.available_space()),
                removable: disk.is_removable(),
            })
            .collect();
        volumes.sort_unstable_by(|a, b| a.mount.cmp(&b.mount).then_with(|| a.name.cmp(&b.name)));
        self.volumes = volumes.into();
        self.storage_at = Some(Instant::now());
    }
}

#[cfg(not(target_os = "macos"))]
fn process_status(status: sysinfo::ProcessStatus) -> Option<&'static str> {
    use sysinfo::ProcessStatus::*;
    Some(match status {
        Idle => "Idle",
        Run => "Runnable",
        Sleep => "Sleeping",
        Stop => "Stopped",
        Zombie => "Zombie",
        Tracing => "Tracing",
        Dead => "Dead",
        Wakekill | Waking => "Waking",
        Parked => "Parked",
        LockBlocked | UninterruptibleDiskSleep => "Blocked",
        Suspended => "Suspended",
        Unknown(_) => return None,
    })
}

// Sysinfo's macOS utilization can retain the last nonzero reading for an idle process.
pub(super) fn process_cpu(previous_ms: u64, current_ms: u64, elapsed: Duration) -> Option<f32> {
    let delta = current_ms.checked_sub(previous_ms)?;
    (!elapsed.is_zero()).then(|| (delta as f64 / elapsed.as_secs_f64() / 10.0) as f32)
}

fn cpu_value(ready: bool, value: f32) -> Option<f32> {
    (ready && value.is_finite() && value >= 0.0).then_some(value)
}

fn read_host(system: &System) -> Host {
    let name = if cfg!(target_os = "macos") {
        Some("macOS".to_owned())
    } else {
        System::name().ok()
    };
    let os = match (name, System::os_version().ok()) {
        (Some(name), Some(version)) => Some(label(&format!("{name} {version}"))),
        (Some(value), None) | (None, Some(value)) => Some(label(&value)),
        (None, None) => None,
    };
    Host {
        os,
        architecture: label(&System::cpu_arch()),
        hostname: System::host_name().ok().map(|value| label(&value)),
        kernel: System::kernel_version().ok().map(|value| label(&value)),
        cpu_model: system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().trim())
            .filter(|value| !value.is_empty())
            .map(label),
        physical_cores: System::physical_core_count()
            .ok()
            .filter(|&count| count > 0),
    }
}
