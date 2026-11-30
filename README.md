# Flux

*System monitoring, simplified.*

A read-only terminal monitor for macOS and Linux. CPU, memory, disk, and network readouts sit above a searchable process list.

![Flux showing live CPU, memory, storage, network, and process data in Catppuccin Mocha](docs/flux-mocha.png)

*Live capture on Apple Silicon. Hostname anonymized.*

## Install

Clone the repository and install with stable Rust 1.95 or newer.

```sh
git clone https://github.com/biasedfilms/flux-resource-manager.git
cd flux-resource-manager
cargo install --path . --locked
flux
```

Use `cargo run --release --locked` to run from the checkout. The `flux` name on the registry belongs to an InfluxDB client. [crates.io entry](https://crates.io/crates/flux)

## Use

```sh
flux --refresh 500
flux --sort memory
flux --theme mono --ascii
```

Flux refreshes once a second by default and uses Catppuccin Mocha. See `flux --help` for all flags. [Catppuccin palette](https://catppuccin.com/palette/)

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Switch views |
| `↑` / `↓` or `k` / `j` | Move or scroll. Use `Page Up` / `Page Down` for a full page. |
| `/` | Find a process by name or PID. `Enter` applies the filter. `Esc` cancels edits or clears an applied filter. |
| `s` / `r` | Change the sort column or reverse the order |
| `p` | Pause or resume updates |
| `?` | Show all shortcuts |
| `q` / `Ctrl+C` | Quit |

## Platforms

Live-tested on Apple Silicon macOS. Linux ARM64 passed a compile check. Linux terminal behavior still needs live testing.

Read how Flux samples, measures storage, and handles platform differences. [Metrics and benchmark](docs/metrics.md)

CI targets Ubuntu and Apple Silicon macOS. [Workflow](.github/workflows/ci.yml)

Created by Mikael Kalesaran. [MIT License](LICENSE).
