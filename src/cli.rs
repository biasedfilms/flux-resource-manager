use clap::{Parser, ValueEnum};
use sysinfo::MINIMUM_CPU_UPDATE_INTERVAL;

const MIN_REFRESH_MS: u64 = MINIMUM_CPU_UPDATE_INTERVAL.as_millis() as u64;
const MAX_REFRESH_MS: u64 = 60_000;

#[derive(Parser)]
#[command(
    version,
    about = "System monitoring, simplified.",
    after_help = "Created by Mikael Kalesaran"
)]
pub struct Cli {
    /// Sample interval in milliseconds
    #[arg(long, value_name = "MS", default_value_t = 1000,
          value_parser = clap::value_parser!(u64).range(MIN_REFRESH_MS..=MAX_REFRESH_MS))]
    pub refresh: u64,

    /// Initial process sort column
    #[arg(long, value_enum, default_value_t = Sort::Cpu)]
    pub sort: Sort,

    /// Dashboard color theme
    #[arg(long, value_enum, default_value_t = ThemeChoice::Mocha)]
    pub theme: ThemeChoice,

    /// Use ASCII bars, graphs, and borders
    #[arg(long)]
    pub ascii: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Sort {
    Cpu,
    Memory,
    Pid,
    Name,
}

impl Sort {
    pub fn descending(self) -> bool {
        matches!(self, Self::Cpu | Self::Memory)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "RSS",
            Self::Pid => "PID",
            Self::Name => "Name",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Pid,
            Self::Pid => Self::Name,
            Self::Name => Self::Cpu,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ThemeChoice {
    Mocha,
    Mono,
}
