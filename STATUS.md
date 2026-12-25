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
