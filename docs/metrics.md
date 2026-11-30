# Metrics and platform notes

Flux accepts a refresh interval of 200–60,000 ms. It keeps 120 samples per graph. CPU and traffic rates need two observations, including after a resume. A terminal smaller than 40×12 cells shows a resize notice.

Mocha uses true color when available, with 256-color and ANSI fallbacks. `--theme mono` and `NO_COLOR` use the terminal's own colors. `--ascii` replaces the block graphics and borders.

- **CPU and processes.** Total and per-core CPU use a 0–100% scale. A process using one full logical core reads 100%. A process can exceed that figure by using more cores. Memory in the process list is resident set size (RSS). On macOS, Flux reads names and states from `/bin/ps` about every two seconds at the default refresh interval.
- **Memory.** Available RAM is physical capacity minus OS-reported used RAM. macOS memory pressure is a separate indicator. Swap appears when the OS reports a capacity.
- **Storage.** Flux refreshes capacities about every five seconds at the default interval. APFS volumes can share space, so Flux reports each mount individually. Sysinfo lists browsable local volumes on macOS. Its Linux backend excludes network mounts and temporary filesystems such as `tmpfs`.
- **Network.** Rates use byte-counter deltas and elapsed time. Interface changes and counter resets establish a fresh baseline. Totals reflect currently visible interfaces, including loopback and tunnels. The same traffic can cross more than one interface.

Missing or restricted readings appear as `N/A`.

## Release measurement

One 30-second run on an Apple M5 with macOS 27.2.1 used a 118×36 terminal and the default one-second refresh. Flux averaged 5.0% of one core and reached 12.2 MiB peak RSS. The release binary was 1.67 MiB.

## Local checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo build --release --locked
```
