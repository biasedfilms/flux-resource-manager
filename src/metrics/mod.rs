mod collect;
mod network;
#[cfg(target_os = "macos")]
mod process_metadata;

use std::{collections::VecDeque, sync::Arc};

pub use collect::Sampler;

#[cfg(test)]
mod tests;

pub const HISTORY_LEN: usize = 120;

pub struct History<T> {
    pub values: VecDeque<Option<T>>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            values: VecDeque::with_capacity(HISTORY_LEN),
        }
    }
}

impl<T> History<T> {
    pub fn push(&mut self, value: Option<T>) {
        if self.values.len() == HISTORY_LEN {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }
}

pub fn percent(part: u64, total: u64) -> Option<f32> {
    (total != 0).then(|| (part as f64 / total as f64 * 100.0) as f32)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    pub total: u64,
    pub available: u64,
}

impl Capacity {
    fn new(total: u64, available: u64) -> Option<Self> {
        (total > 0 && available <= total).then_some(Self { total, available })
    }

    fn from_used(total: u64, used: u64) -> Option<Self> {
        Self::new(total, total.checked_sub(used)?)
    }

    pub fn used(self) -> u64 {
        self.total - self.available
    }

    pub fn percent(self) -> f32 {
        percent(self.used(), self.total).unwrap_or_default()
    }
}

pub struct Volume {
    pub name: String,
    pub mount: String,
    pub capacity: Option<Capacity>,
    pub removable: bool,
}

#[derive(Default)]
pub struct Network {
    pub interfaces: Vec<Interface>,
    pub received_rate: Option<f64>,
    pub sent_rate: Option<f64>,
    pub received: u64,
    pub sent: u64,
}

pub struct Interface {
    pub name: String,
    pub received_rate: Option<f64>,
    pub sent_rate: Option<f64>,
    pub received: u64,
    pub sent: u64,
}

pub struct ProcessRow {
    pub pid: u32,
    pub start_time: u64,
    pub name: String,
    pub folded_name: String,
    pub cpu: Option<f32>,
    pub memory: Option<u64>,
    pub status: Option<&'static str>,
}

impl ProcessRow {
    pub fn new(
        pid: u32,
        start_time: u64,
        name: String,
        cpu: Option<f32>,
        memory: Option<u64>,
        status: Option<&'static str>,
    ) -> Self {
        Self {
            pid,
            start_time,
            folded_name: name.to_lowercase(),
            name,
            cpu,
            memory,
            status,
        }
    }

    pub fn identity(&self) -> (u32, u64) {
        (self.pid, self.start_time)
    }
}

#[derive(Default)]
pub struct Host {
    pub os: Option<String>,
    pub architecture: String,
    pub hostname: Option<String>,
    pub kernel: Option<String>,
    pub cpu_model: Option<String>,
    pub physical_cores: Option<usize>,
}

#[derive(Default)]
pub struct Snapshot {
    pub host: Arc<Host>,
    pub uptime_seconds: Option<u64>,
    pub cpu: Option<f32>,
    pub cores: Vec<Option<f32>>,
    pub memory: Option<Capacity>,
    pub swap: Option<Capacity>,
    pub volumes: Arc<[Volume]>,
    pub network: Network,
    pub processes: Vec<ProcessRow>,
}

fn label(value: &str) -> String {
    if value.is_empty() {
        "N/A".to_owned()
    } else if value.chars().any(char::is_control) {
        value
            .chars()
            .map(|ch| if ch.is_control() { ' ' } else { ch })
            .collect()
    } else {
        value.to_owned()
    }
}
