use std::{
    io::{self, IsTerminal, Stdout},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use signal_hook::{
    consts::signal::{SIGHUP, SIGINT, SIGQUIT, SIGTERM},
    flag, low_level,
};

pub type Screen = Terminal<CrosstermBackend<Stdout>>;

pub struct Session {
    pub screen: Screen,
    _restore: RestoreTerminal,
}

impl Session {
    pub fn open() -> io::Result<Self> {
        let mut stdout = io::stdout();
        if !io::stdin().is_terminal() || !stdout.is_terminal() {
            return Err(io::Error::other(
                "Flux requires an interactive terminal on stdin and stdout",
            ));
        }
        if std::env::var("TERM").as_deref() == Ok("dumb") {
            return Err(io::Error::other(
                "Flux requires a terminal with cursor addressing (TERM=dumb)",
            ));
        }
        terminal::enable_raw_mode()?;
        // Arm cleanup before writing to the terminal, including partial setup failures.
        let restore = RestoreTerminal;
        execute!(stdout, EnterAlternateScreen, Hide)?;
        let screen = Terminal::new(CrosstermBackend::new(stdout))?;
        Ok(Self {
            screen,
            _restore: restore,
        })
    }
}

struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
        let _ = execute!(stdout, Show);
        let _ = terminal::disable_raw_mode();
    }
}

pub struct Signals {
    received: Arc<AtomicUsize>,
    registrations: Vec<signal_hook::SigId>,
}

impl Signals {
    pub fn install() -> io::Result<Self> {
        let mut signals = Self {
            received: Arc::default(),
            registrations: Vec::with_capacity(4),
        };
        for signal in [SIGINT, SIGTERM, SIGHUP, SIGQUIT] {
            signals.registrations.push(flag::register_usize(
                signal,
                signals.received.clone(),
                signal as usize,
            )?);
        }
        Ok(signals)
    }

    pub fn exit_status(&self) -> Option<u8> {
        let signal = self.received.load(Ordering::Relaxed) as u8;
        (signal != 0).then_some(128 + signal)
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        for id in self.registrations.drain(..) {
            low_level::unregister(id);
        }
    }
}
