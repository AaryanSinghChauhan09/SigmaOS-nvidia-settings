# SigmaOS-nvidia-settings — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS GPU driver configuration, PRIME offload & power/thermal profile manager
- **Category / Domain:** `system` (Kernel, Bootloader & Hardware Abstraction)
- **Primary Language:** `Rust` · **Source Files:** 2 (306 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `nvidia-settings`, `gpu-config`, `prime-profile`
- **Depends On:** `SigmaOS-system76-power`, `SigmaOS-dkms`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-nvidia-settings-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Arch/Linux LTS & hardened kernels, FreeBSD/OpenBSD kernel isolation, Redox/seL4 capability microkernel & Tock capsule patterns, systemd-boot/GRUB/Limine.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Integrate PRIME offload env generation with SigmaOS-system76-power
- **Test evidence:** cargo test --offline (3 AAA integration tests: DRM/hwmon sysfs telemetry parsing, dry-run/apply PRIME + PowerMizer profile persistence, fan/traversal validation)
- Declared next milestone: Integrate PRIME offload env generation with SigmaOS-system76-power
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
