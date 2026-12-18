# Flux

Flux is a read-only system monitor written in Rust. CPU, memory, storage and network activity sit above a searchable list of processes. Press / to narrow the list by name or PID, then p to pause the readings while you compare them.

![Flux showing live CPU, memory, storage, network, and process data in Catppuccin Mocha](docs/flux-mocha.png)

The display refreshes once a second by default. The screenshot uses [Catppuccin Mocha](https://catppuccin.com/palette/).

## Keyboard shortcuts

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
