# SigmaOS-nvidia-settings

SigmaOS GPU driver configuration, PRIME offload & power/thermal profile manager (`sigmaos-nvidia-settings`).

## Capabilities

- **DRM/Sysfs Telemetry (`telemetry`):** Reads GPU PCI vendor ID, power cap (mW), and temperature (mC) from `/sys/class/drm/card*` or test fixtures.
- **PRIME & PowerMizer Profiles (`set`):** Configures `integrated`, `on-demand`, and `performance` PRIME modes (with `__NV_PRIME_RENDER_OFFLOAD` env vars), PowerMizer scaling, and fan targets with `--dry-run` default, `--apply`, and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-system76-power](https://github.com/AaryanSinghChauhan09/SigmaOS-system76-power) — declared dependency
