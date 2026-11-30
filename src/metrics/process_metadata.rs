use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

use sysinfo::{Pid, Process};

use super::label;

const METADATA_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct ProcessMetadata {
    read_at: Option<Instant>,
    rows: HashMap<(Pid, u64), Metadata>,
}

pub(super) struct Metadata {
    pub name: Option<String>,
    pub status: Option<&'static str>,
}

impl ProcessMetadata {
    pub fn refresh(&mut self, processes: &HashMap<Pid, Process>, baseline: bool) {
        let now = Instant::now();
        if !baseline
            && self
                .read_at
                .is_some_and(|last| now.duration_since(last) < METADATA_INTERVAL)
        {
            return;
        }
        self.read_at = Some(now);
        self.rows.clear();
        // Sysinfo can retain the original name after exec and old BSD state after a stop.
        let Ok(output) = Command::new("/bin/ps")
            .args(["-axww", "-o", "pid=,state=,comm="])
            .output()
        else {
            return;
        };
        if output.status.success() {
            self.rows.extend(
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter_map(|line| {
                        let (pid, metadata) = parse(line)?;
                        Some(((pid, processes.get(&pid)?.start_time()), metadata))
                    }),
            );
        }
    }

    pub fn get(&self, pid: Pid, start: u64) -> Option<&Metadata> {
        self.rows.get(&(pid, start))
    }
}

fn parse(line: &str) -> Option<(Pid, Metadata)> {
    let space = |ch: char| ch.is_ascii_whitespace();
    let (pid, rest) = line.trim_start().split_once(space)?;
    let pid = Pid::from_u32(pid.parse().ok()?);
    let rest = rest.trim_start();
    let (state, command) = rest.split_once(space).unwrap_or((rest, ""));
    let status = match state.as_bytes().first()? {
        b'I' => Some("Idle"),
        b'R' => Some("Runnable"),
        b'S' => Some("Sleeping"),
        b'T' => Some("Stopped"),
        b'U' => Some("Blocked"),
        b'Z' => Some("Zombie"),
        _ => None,
    };
    let command = command.trim();
    // ps can escape non-printing characters. Sysinfo retains the native executable name.
    let name = if command.contains('\\') || command.starts_with('(') {
        None
    } else {
        Path::new(command)
            .file_name()
            .and_then(|name| name.to_str())
            .map(label)
    };
    Some((pid, Metadata { name, status }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_primary_state_flag_and_full_unicode_basename() {
        let (pid, info) = parse("  710 Ss+ /Applications/Flux Tool/Flux 睡眠").expect("ps row");
        assert_eq!(pid, Pid::from_u32(710));
        assert_eq!(info.status, Some("Sleeping"));
        assert_eq!(info.name.as_deref(), Some("Flux 睡眠"));
        assert_eq!(
            parse("  711 T< ").and_then(|(_, info)| info.status),
            Some("Stopped")
        );
        assert_eq!(
            parse("  712 U ").and_then(|(_, info)| info.status),
            Some("Blocked")
        );
        assert!(parse(" PID STATE").is_none());
        assert!(
            parse("  712 ? ")
                .and_then(|(_, info)| info.status)
                .is_none()
        );
        assert!(
            parse(r" 713 Rs /tmp/escaped\012name")
                .and_then(|(_, info)| info.name)
                .is_none()
        );
    }
}
