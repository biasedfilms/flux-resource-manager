use super::*;
use crate::cli::{Sort, ThemeChoice};
use crate::theme::Depth;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn values_use_binary_units_and_do_not_invent_missing_percentages() {
    assert_eq!(bytes(0), "0 B");
    assert_eq!(bytes(1023), "1023 B");
    assert_eq!(bytes(1024), "1.0 KiB");
    assert_eq!(bytes(1536), "1.5 KiB");
    assert_eq!(bytes(1 << 40), "1.0 TiB");
    assert_eq!(percentage(None), "N/A");
    assert_eq!(percentage(Some(135.5)), "135.5%");
}

#[test]
fn dashboard_and_details_fit_common_and_extreme_terminal_sizes() {
    for (width, height) in [
        (0, 0),
        (1, 1),
        (39, 11),
        (40, 12),
        (60, 18),
        (80, 24),
        (118, 38),
        (200, 55),
    ] {
        for view in View::ALL {
            let mut app = App::new(Sort::Cpu);
            app.view = view;
            let theme = Theme::new(ThemeChoice::Mocha, Depth::TrueColor, false);
            let mut terminal =
                Terminal::new(TestBackend::new(width, height)).expect("test terminal");
            terminal
                .draw(|frame| draw(frame, &mut app, &theme))
                .expect("test draw");
            if width >= 40 && height >= 12 {
                let rendered = terminal.backend().to_string();
                assert!(rendered.contains(view.title()));
                assert!(rendered.contains("0.1.0"));
            } else if width >= 21 && height >= 1 {
                assert!(terminal.backend().to_string().contains("Resize"));
            }
        }
    }
}

#[test]
fn mono_ascii_renders_filters_and_help() {
    let mut app = App::new(Sort::Memory);
    app.begin_search();
    app.set_query("界".repeat(120));
    let theme = Theme::new(ThemeChoice::Mono, Depth::Ansi, true);
    let mut terminal = Terminal::new(TestBackend::new(54, 18)).expect("test terminal");
    terminal
        .draw(|frame| draw(frame, &mut app, &theme))
        .expect("test draw");
    assert!(terminal.backend().to_string().contains("FLUX"));
    assert!(terminal.backend().to_string().contains("Enter apply"));
    app.cancel_search();
    app.help = true;
    terminal
        .draw(|frame| draw(frame, &mut app, &theme))
        .expect("test draw");
    assert!(
        terminal
            .backend()
            .to_string()
            .contains("Keyboard shortcuts")
    );
    assert!(terminal.backend().to_string().contains("Ctrl+C"));
}

#[test]
fn smallest_supported_terminal_shows_all_shortcuts() {
    let mut app = App::new(Sort::Cpu);
    app.help = true;
    let theme = Theme::new(ThemeChoice::Mocha, Depth::TrueColor, false);
    let mut terminal = Terminal::new(TestBackend::new(40, 12)).expect("test terminal");
    terminal
        .draw(|frame| draw(frame, &mut app, &theme))
        .expect("test draw");
    let screen = terminal.backend().to_string();
    assert!(screen.contains("Sort / reverse"));
    assert!(screen.contains("Pause / resume"));
}

#[test]
fn volume_capacity_and_units_fit_in_narrow_and_wide_views() {
    use crate::metrics::{Snapshot, Volume};

    let mut app = App::new(Sort::Cpu);
    app.view = View::Volumes;
    app.accept(Snapshot {
        volumes: vec![Volume {
            name: "Archive".into(),
            mount: "/Volumes/Archive".into(),
            capacity: Some(Capacity {
                total: 100 << 30,
                available: 25 << 30,
            }),
            removable: true,
        }]
        .into(),
        ..Snapshot::default()
    });
    let theme = Theme::new(ThemeChoice::Mocha, Depth::TrueColor, false);
    for (width, height) in [(40, 12), (118, 36)] {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("test terminal");
        terminal
            .draw(|frame| draw(frame, &mut app, &theme))
            .expect("test draw");
        let content = terminal.backend().to_string();
        for value in [
            "/Volumes/Archive",
            "75.0%",
            "75.0 GiB",
            "25.0 GiB",
            "100.0 GiB",
        ] {
            assert!(
                content.contains(value),
                "missing {value} at size {width}x{height}"
            );
        }
    }
}
