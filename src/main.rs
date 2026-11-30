#![forbid(unsafe_code)]

mod app;
mod cli;
mod event;
mod metrics;
mod terminal;
mod theme;
mod ui;

use std::{
    io,
    process::ExitCode,
    sync::mpsc::TryRecvError,
    time::{Duration, Instant},
};

use clap::Parser;

use crate::{
    app::App,
    cli::Cli,
    event::Action,
    metrics::Sampler,
    terminal::{Session, Signals},
    theme::Theme,
};

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("flux: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> io::Result<u8> {
    let signals = Signals::install()?;
    let mut session = Session::open()?;
    let theme = Theme::detect(cli.theme, cli.ascii);
    let sampler = Sampler::spawn()?;
    let mut app = App::new(cli.sort);
    let interval = Duration::from_millis(cli.refresh);
    let mut next = Instant::now();
    let mut in_flight = false;
    let mut baseline = true;
    let mut discard = false;
    let mut redraw = true;

    loop {
        if let Some(status) = signals.exit_status() {
            return Ok(status);
        }
        match sampler.result.try_recv() {
            Ok(sample) => {
                in_flight = false;
                let sample = sample?;
                if !discard {
                    app.accept(sample);
                    redraw = true;
                }
            }
            Err(TryRecvError::Disconnected) => {
                return Err(io::Error::other("metric sampler stopped"));
            }
            Err(TryRecvError::Empty) => {}
        }
        let now = Instant::now();
        if !app.paused && !in_flight && now >= next {
            sampler
                .request
                .send(baseline)
                .map_err(|_| io::Error::other("metric sampler stopped"))?;
            next = now + interval;
            in_flight = true;
            baseline = false;
            discard = false;
        }
        if redraw {
            session
                .screen
                .draw(|frame| ui::draw(frame, &mut app, &theme))?;
            redraw = false;
        }
        let timeout = if in_flight {
            Duration::from_millis(25)
        } else if app.paused {
            Duration::from_millis(200)
        } else {
            next.saturating_duration_since(Instant::now())
                .min(Duration::from_millis(200))
        };
        let was_paused = app.paused;
        match event::poll(&mut app, timeout)? {
            Action::Quit(code) => return Ok(code),
            Action::Redraw => redraw = true,
            Action::None => {}
        }
        if app.paused != was_paused {
            if app.paused {
                discard = in_flight;
            } else {
                baseline = true;
                next = Instant::now();
            }
        }
    }
}
