# SigmaOS-nvidia-settings Wiki

`SigmaOS-nvidia-settings` is the SigmaOS GPU driver configuration, PRIME offload & power/thermal profile manager (`sigmaos-nvidia-settings`).

## Implemented Features

- `telemetry`: Reads GPU vendor ID, power cap, and temperature from DRM/hwmon sysfs.
- `set`: Applies PRIME (`integrated`, `on-demand`, `performance`), PowerMizer (`adaptive`, `maximum`, `auto`), and fan target profiles (`--dry-run` default, `--apply`, `--json`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`3/3` AAA integration tests passing)
