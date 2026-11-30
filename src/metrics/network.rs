use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    time::Instant,
};

use sysinfo::MacAddr;

use super::{Interface, Network, label};

#[derive(Clone, Copy)]
pub(super) struct Counters {
    pub received: u64,
    pub sent: u64,
    pub address: MacAddr,
}

#[derive(Default)]
pub(super) struct Traffic {
    sampled: Option<Instant>,
    previous: HashMap<OsString, Counters>,
    current: HashMap<OsString, Counters>,
}

impl Traffic {
    pub fn reset(&mut self) {
        self.sampled = None;
        self.previous.clear();
    }

    pub fn update<K: AsRef<OsStr>>(
        &mut self,
        now: Instant,
        counters: impl IntoIterator<Item = (K, Counters)>,
    ) -> Network {
        let elapsed = self
            .sampled
            .replace(now)
            .and_then(|then| now.checked_duration_since(then))
            .map(|duration| duration.as_secs_f64())
            .filter(|seconds| *seconds > 0.0);
        let mut network = Network::default();
        for (name, current) in counters {
            let name = name.as_ref();
            let previous = self
                .previous
                .get(name)
                .filter(|old| old.address == current.address)
                .zip(elapsed);
            let received_rate =
                previous.and_then(|(old, seconds)| rate(current.received, old.received, seconds));
            let sent_rate =
                previous.and_then(|(old, seconds)| rate(current.sent, old.sent, seconds));
            if let Some(received) = received_rate {
                *network.received_rate.get_or_insert(0.0) += received;
            }
            if let Some(sent) = sent_rate {
                *network.sent_rate.get_or_insert(0.0) += sent;
            }
            network.received = network.received.saturating_add(current.received);
            network.sent = network.sent.saturating_add(current.sent);
            network.interfaces.push(Interface {
                name: label(&name.to_string_lossy()),
                received_rate,
                sent_rate,
                received: current.received,
                sent: current.sent,
            });
            self.current.insert(name.to_owned(), current);
        }
        network
            .interfaces
            .sort_unstable_by(|a, b| a.name.cmp(&b.name));
        std::mem::swap(&mut self.current, &mut self.previous);
        self.current.clear();
        network
    }
}

fn rate(current: u64, previous: u64, seconds: f64) -> Option<f64> {
    current
        .checked_sub(previous)
        .map(|delta| delta as f64 / seconds)
}
