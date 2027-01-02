# SigmaOS-nvidia-settings

SigmaOS GPU driver configuration, PRIME offload & power/thermal profile manager

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `nvidia-settings`, `gpu-config`, `prime-profile`
- **Depends on:** `SigmaOS-system76-power`, `SigmaOS-dkms`
- **Test evidence:** `cargo test --offline (3 AAA integration tests: DRM/hwmon sysfs telemetry parsing, dry-run/apply PRIME + PowerMizer profile persistence, fan/traversal validation)`
- **Next milestone:** Integrate PRIME offload env generation with SigmaOS-system76-power

## Overview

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

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-nvidia-settings)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
