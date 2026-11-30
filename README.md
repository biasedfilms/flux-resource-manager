# Flux

System monitoring, simplified. Flux is a local, read-only terminal monitor for macOS and Linux. Its dashboard pairs a pixel wordmark and block graphs with the [Catppuccin Mocha palette](https://catppuccin.com/palette/).

![Flux on macOS with CPU, memory, storage, network, and process panels](docs/flux-mocha.png)

The screenshot shows live readings from the Apple Silicon build in a 118×36 terminal. The hostname was anonymized.

## Install

From a checkout of this repository, use stable Rust 1.95 or newer.

```sh
cargo install --path . --locked
flux
```

To run from the checkout, use `cargo run --release --locked`. The `flux` registry name belongs to an InfluxDB client. [crates.io package](https://crates.io/crates/flux)

## Usage

```sh
flux --refresh 500
flux --refresh 1000 --sort cpu
flux --sort memory --theme mocha
flux --theme mono --ascii
flux --help
flux --version
```

The default interval is 1,000 ms. Flux accepts 200–60,000 ms on macOS and Linux, with the minimum set by Sysinfo’s CPU sampling interval. Use both an interactive terminal input and output. The dashboard condenses on small windows and shows a resize notice below 40 columns or 12 rows.

Mocha uses true color when the terminal advertises it, with 256-color and ANSI fallbacks. `--theme mono` and `NO_COLOR` use the terminal’s foreground and background with bold and reverse-video selection. Use `--ascii` for ASCII borders, bars, history, and indicators. Flux also selects those glyphs on VT100 terminals and in non-UTF-8 locales.

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Cycle through Overview, Processes, Cores, Volumes, Interfaces, and System |
| `↑` / `↓` or `k` / `j` | Move process selection or scroll the current detail view |
| `Page Up` / `Page Down` | Move one page |
| `/` | Filter processes by case-insensitive name or exact PID |
| `Enter` / `Esc` | Apply or cancel an edit. `Esc` clears an applied filter. |
| `Ctrl+U` | Clear the search text while editing |
| `s` / `r` | Cycle CPU, RSS, PID, and name sort columns or reverse the current order |
| `p` | Pause or resume sampling |
| `?` / `Esc` | Open or dismiss the shortcut reference |
| `q` / `Ctrl+C` | Quit |

## Reading the metrics

- **CPU.** The total and per-core bars use a 0–100% scale. A process uses 100% for one fully occupied logical core and can exceed 100% across multiple cores. Flux needs two observations for CPU and traffic rates, including after resuming. Each graph keeps up to 120 samples.
- **Memory.** RAM utilization is OS-reported physical memory used divided by physical capacity. Available RAM is capacity minus used RAM. On macOS, memory pressure is a separate OS indicator. Swap appears when the OS reports a capacity.
- **Storage.** Capacities describe individual mounts and refresh about every five seconds at the default interval. APFS volumes can share a pool, so Flux shows per-mount figures without aggregating them. Sysinfo reports browsable local volumes on macOS and excludes network and temporary mounts such as `tmpfs` on Linux.
- **Network.** Rates use byte-counter deltas and measured elapsed time. A new interface, changed hardware address, or reset counter needs a fresh baseline. Cumulative figures sum the counters of currently visible interfaces, including loopback and tunnels. An interface can disappear from the sum, and traffic can cross multiple interfaces.
- **Processes.** The explorer shows resident memory (RSS) and tracks the selected PID and process start time across samples. macOS names and states use a read-only `/bin/ps` snapshot about once every two seconds at the default refresh interval. Restricted or missing values appear as `N/A`.

## Develop

The terminal thread handles input and draws changed frames. A single worker reuses Sysinfo readers and sends snapshots over a bounded channel. Application state owns process selection, filtering, and history. Ratatui draws the views using semantic colors defined in `src/theme.rs`. A terminal guard restores the screen, cursor, and raw mode on exit, including on `SIGINT`, `SIGTERM`, `SIGHUP`, and `SIGQUIT`. The OS ends the process immediately on `SIGKILL`, before cleanup can run.

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

The release build ran on an Apple M5 with macOS 27.2.1. The `aarch64-unknown-linux-gnu` target passed `cargo check`. Linux runtime behavior still needs verification.

In one 30-second Apple M5 run at the default refresh interval in a 118×36 terminal, the release build averaged 5.0% of one core and reached 12.2 MiB peak RSS.

Created by Mikael Kalesaran. [MIT License](LICENSE).
