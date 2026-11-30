use super::*;

fn row(pid: u32, name: &str, cpu: Option<f32>, memory: u64) -> ProcessRow {
    ProcessRow::new(pid, 1, name.to_owned(), cpu, Some(memory), None)
}

fn sample(rows: Vec<ProcessRow>) -> Snapshot {
    Snapshot {
        processes: rows,
        ..Snapshot::default()
    }
}

#[test]
fn first_measured_cpu_order_starts_at_the_top_until_the_user_moves() {
    let not_ready = || {
        sample(vec![
            row(1, "low", None, 1),
            row(2, "high", None, 2),
            row(3, "middle", None, 3),
        ])
    };
    let ready = || {
        sample(vec![
            row(1, "low", Some(1.0), 1),
            row(2, "high", Some(20.0), 2),
            row(3, "middle", Some(10.0), 3),
        ])
    };
    let mut app = App::new(Sort::Cpu);
    app.accept(not_ready());
    app.accept(ready());
    assert_eq!(app.selected_pid(), Some(2));

    let mut app = App::new(Sort::Cpu);
    app.accept(not_ready());
    app.move_selection(2, 5);
    app.accept(ready());
    assert_eq!(app.selected_pid(), Some(3));
}

fn pids(app: &App) -> Vec<u32> {
    app.visible
        .iter()
        .map(|&index| app.sample.processes[index].pid)
        .collect()
}

#[test]
fn process_order_is_deterministic_and_missing_metrics_stay_last() {
    let mut app = App::new(Sort::Cpu);
    app.accept(sample(vec![
        row(8, "Beta", None, 20),
        row(12, "aardvark", Some(150.0), 10),
        row(4, "Gamma", Some(2.0), 30),
        row(2, "delta", Some(2.0), 0),
    ]));
    assert_eq!(pids(&app), [12, 2, 4, 8]);
    app.reverse_sort();
    assert_eq!(pids(&app), [2, 4, 12, 8]);
    app.cycle_sort();
    assert_eq!(pids(&app), [4, 8, 12, 2]);
    app.cycle_sort();
    assert_eq!(pids(&app), [2, 4, 8, 12]);
    app.cycle_sort();
    assert_eq!(pids(&app), [12, 8, 2, 4]);
}

#[test]
fn refresh_preserves_pid_and_keeps_scroll_in_bounds_when_it_disappears() {
    let mut app = App::new(Sort::Pid);
    app.accept(sample(
        (1..=10)
            .map(|id| row(id, "test", None, id.into()))
            .collect(),
    ));
    app.move_selection(8, 3);
    assert_eq!(app.selected_pid(), Some(9));
    assert_eq!(app.process_offset, 6);
    app.reverse_sort();
    app.accept(sample(vec![
        row(20, "new", None, 0),
        row(9, "test", None, 0),
    ]));
    assert_eq!(app.selected_pid(), Some(9));
    app.accept(sample(vec![row(20, "new", None, 0)]));
    assert_eq!(app.selected_pid(), Some(20));
    app.accept(sample(vec![]));
    assert_eq!(app.selected_pid(), None);
    assert_eq!(app.process_offset, 0);
}

#[test]
fn search_is_case_insensitive_supports_pids_and_can_be_cancelled() {
    let mut app = App::new(Sort::Pid);
    app.accept(sample(vec![
        row(1, "Éditeur", None, 0),
        row(22, "shell", None, 0),
    ]));
    app.move_selection(1, 3);
    app.begin_search();
    app.set_query("éDI".to_owned());
    assert_eq!(pids(&app), [1]);
    app.cancel_search();
    assert_eq!(pids(&app), [1, 22]);
    assert_eq!(app.selected_pid(), Some(22));
    app.begin_search();
    app.set_query("22".to_owned());
    app.apply_search();
    assert_eq!(pids(&app), [22]);
    assert_eq!(app.query(), "22");
}
