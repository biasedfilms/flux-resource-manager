use super::{
    network::{Counters, Traffic},
    *,
};
use std::time::{Duration, Instant};

#[test]
fn percentages_and_capacities_handle_missing_or_inconsistent_totals() {
    assert_eq!(percent(1, 4), Some(25.0));
    assert_eq!(percent(0, 4), Some(0.0));
    assert_eq!(percent(1, 0), None);
    assert_eq!(Capacity::new(0, 0), None);
    assert_eq!(Capacity::new(100, 101), None);
    assert_eq!(Capacity::from_used(100, 101), None);
    assert_eq!(Capacity::from_used(100, 75), Capacity::new(100, 25));
    let usage = Capacity::new(100, 25).expect("valid capacity");
    assert_eq!((usage.used(), usage.percent()), (75, 75.0));
}

#[test]
fn bounded_history_keeps_recent_samples_and_retains_gaps() {
    let mut history = History::default();
    for n in 0..HISTORY_LEN {
        history.push(Some(n));
    }
    history.push(None);
    assert_eq!(history.values.len(), HISTORY_LEN);
    assert_eq!(history.values.front(), Some(&Some(1)));
    assert_eq!(history.values.back(), Some(&None));
}

#[test]
fn traffic_rates_use_elapsed_time_and_baseline_each_interface() {
    let start = Instant::now();
    let mut traffic = Traffic::default();
    let first = traffic.update(
        start,
        [("en0", counter(100, 500)), ("gone", counter(4000, 0))],
    );
    assert_eq!(first.received_rate, None);
    let second = traffic.update(
        start + Duration::from_millis(2500),
        [("en0", counter(250, 550)), ("new", counter(999_999, 0))],
    );
    assert_eq!(second.received_rate, Some(60.0));
    assert_eq!(second.sent_rate, Some(20.0));
    assert_eq!(second.received, 1_000_249);
    assert_eq!(
        second
            .interfaces
            .iter()
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>(),
        ["en0", "new"]
    );
    assert_eq!(second.interfaces[1].received_rate, None);
    let third = traffic.update(
        start + Duration::from_millis(3000),
        [("gone", counter(5000, 25))],
    );
    assert_eq!(third.received_rate, None);
    assert_eq!(third.sent_rate, None);
}

#[test]
fn counter_resets_are_scoped_to_each_direction_and_time_must_advance() {
    let start = Instant::now();
    let mut traffic = Traffic::default();
    traffic.update(start, [("en0", counter(200, 80))]);
    let second = traffic.update(start + Duration::from_secs(1), [("en0", counter(5, 110))]);
    assert_eq!(second.received_rate, None);
    assert_eq!(second.sent_rate, Some(30.0));
    let third = traffic.update(start + Duration::from_secs(1), [("en0", counter(6, 110))]);
    assert_eq!(third.received_rate, None);
    assert_eq!(third.sent_rate, None);
    let fourth = traffic.update(start + Duration::from_secs(2), [("en0", counter(6, 110))]);
    assert_eq!(fourth.received_rate, Some(0.0));
    assert_eq!(fourth.sent_rate, Some(0.0));
}

#[test]
fn a_reused_interface_name_with_a_new_address_gets_a_new_baseline() {
    let start = Instant::now();
    let mut traffic = Traffic::default();
    let old = Counters {
        address: sysinfo::MacAddr([2, 0, 0, 0, 0, 1]),
        ..counter(100, 100)
    };
    let new = Counters {
        address: sysinfo::MacAddr([2, 0, 0, 0, 0, 2]),
        ..counter(200, 200)
    };
    traffic.update(start, [("en0", old)]);
    let sample = traffic.update(start + Duration::from_secs(1), [("en0", new)]);
    assert_eq!(sample.received_rate, None);
    assert_eq!(sample.sent_rate, None);
    assert_eq!(sample.received, 200);
}

fn counter(received: u64, sent: u64) -> Counters {
    Counters {
        received,
        sent,
        address: sysinfo::MacAddr::UNSPECIFIED,
    }
}

#[test]
fn process_cpu_counts_busy_cores_and_returns_to_zero_after_work_stops() {
    use super::collect::process_cpu;

    let interval = Duration::from_secs(2);
    assert_eq!(process_cpu(1_000, 4_000, interval), Some(150.0));
    assert_eq!(process_cpu(4_000, 4_000, interval), Some(0.0));
    assert_eq!(process_cpu(4_000, 0, interval), None);
    assert_eq!(process_cpu(4_000, 4_001, Duration::ZERO), None);
}
