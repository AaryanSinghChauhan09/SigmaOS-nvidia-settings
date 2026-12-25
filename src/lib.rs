#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS GPU driver configuration, PRIME offload & power/thermal profile manager (`SigmaOS-nvidia-settings`).
//!
//! Provides deterministic DRM/sysfs GPU telemetry parsing, PRIME offload mode
//! selection (`integrated`, `on-demand`, `performance`), PowerMizer mode
//! planning, and `--dry-run`/`--apply` configuration persistence.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-nvidia-settings`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum GpuSettingsError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Validation or parameter error.
    #[error("gpu configuration error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Supported PRIME offload / GPU switching profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimeProfile {
    /// Integrated GPU only (lowest power).
    Integrated,
    /// Dynamic PRIME render offload (`on-demand`).
    OnDemand,
    /// Dedicated GPU primary (`performance`).
    Performance,
}

impl PrimeProfile {
    /// Parse PRIME profile token (`integrated`, `on-demand`, `performance`).
    pub fn parse(raw: &str) -> Result<Self, GpuSettingsError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "integrated" | "intel" | "amd" => Ok(Self::Integrated),
            "on-demand" | "hybrid" => Ok(Self::OnDemand),
            "performance" | "nvidia" => Ok(Self::Performance),
            other => Err(GpuSettingsError::Validation(format!(
                "unsupported PRIME profile '{other}'"
            ))),
        }
    }

    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Integrated => "integrated",
            Self::OnDemand => "on-demand",
            Self::Performance => "performance",
        }
    }

    /// Environment variables for PRIME render offload when running Vulkan/OpenGL apps.
    pub fn offload_env(self) -> Vec<(&'static str, &'static str)> {
        match self {
            Self::Integrated => vec![],
            Self::OnDemand => vec![
                ("__NV_PRIME_RENDER_OFFLOAD", "1"),
                ("__GLX_VENDOR_LIBRARY_NAME", "nvidia"),
                ("__VK_LAYER_NV_optimus", "NVIDIA_only"),
            ],
            Self::Performance => vec![("__GLX_VENDOR_LIBRARY_NAME", "nvidia")],
        }
    }
}

/// PowerMizer / GPU performance mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMizerMode {
    /// Adaptive clock scaling.
    Adaptive,
    /// Maximum performance clocks.
    PreferMaximum,
    /// Auto-managed by driver.
    Auto,
}

impl PowerMizerMode {
    /// Parse PowerMizer mode (`adaptive`, `maximum`, `auto`).
    pub fn parse(raw: &str) -> Result<Self, GpuSettingsError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "adaptive" => Ok(Self::Adaptive),
            "maximum" | "max" => Ok(Self::PreferMaximum),
            "auto" => Ok(Self::Auto),
            other => Err(GpuSettingsError::Validation(format!(
                "unsupported PowerMizer mode '{other}'"
            ))),
        }
    }

    /// Numeric driver attribute value.
    pub fn code(self) -> u8 {
        match self {
            Self::Adaptive => 0,
            Self::PreferMaximum => 1,
            Self::Auto => 2,
        }
    }
}

/// GPU sysfs/proc telemetry snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuTelemetry {
    /// PCI vendor ID (e.g. `0x10de`).
    pub vendor_id: String,
    /// Current power limit in milliwatts, if readable.
    pub power_cap_mw: Option<u64>,
    /// Current GPU temperature in millidegrees Celsius, if readable.
    pub temp_mc: Option<i64>,
}

/// Validate that a path contains no `..` parent traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), GpuSettingsError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(GpuSettingsError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Read GPU telemetry from a sysfs DRM card root (supports fixture directories).
pub fn read_gpu_telemetry(card_sysfs: &Path) -> Result<GpuTelemetry, GpuSettingsError> {
    validate_safe_path(card_sysfs)?;
    let vendor_path = card_sysfs.join("device/vendor");
    let vendor_id = fs::read_to_string(&vendor_path)
        .map_err(|e| GpuSettingsError::Io(e.to_string()))?
        .trim()
        .to_string();

    let power_cap_mw = fs::read_to_string(card_sysfs.join("device/hwmon/hwmon0/power1_cap"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map(|uw| uw / 1000);

    let temp_mc = fs::read_to_string(card_sysfs.join("device/hwmon/hwmon0/temp1_input"))
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok());

    Ok(GpuTelemetry {
        vendor_id,
        power_cap_mw,
        temp_mc,
    })
}

/// Apply or dry-run a PRIME + PowerMizer configuration file write.
pub fn apply_profile(
    profile: PrimeProfile,
    power_mode: PowerMizerMode,
    fan_percent: Option<u8>,
    config_out: Option<&Path>,
    dry_run: bool,
) -> Result<String, GpuSettingsError> {
    if let Some(pct) = fan_percent {
        if pct > 100 {
            return Err(GpuSettingsError::Validation(format!(
                "fan speed {pct}% exceeds 100%"
            )));
        }
    }
    if let Some(p) = config_out {
        validate_safe_path(p)?;
    }

    let mut rendered = format!(
        "# SigmaOS GPU & PRIME configuration\n\
         prime_profile = \"{}\"\n\
         powermizer_mode = {}\n",
        profile.as_str(),
        power_mode.code()
    );
    if let Some(pct) = fan_percent {
        rendered.push_str(&format!("fan_target_percent = {pct}\n"));
    }
    for (k, v) in profile.offload_env() {
        rendered.push_str(&format!("env.{k} = \"{v}\"\n"));
    }

    if !dry_run {
        if let Some(p) = config_out {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| GpuSettingsError::Io(e.to_string()))?;
                }
            }
            fs::write(p, &rendered).map_err(|e| GpuSettingsError::Io(e.to_string()))?;
        }
    }

    Ok(rendered)
}
