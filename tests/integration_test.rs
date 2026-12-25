use std::fs;
use std::path::Path;

use sigmaos_nvidia_settings_lib::{
    apply_profile, read_gpu_telemetry, validate_safe_path, GpuSettingsError, PowerMizerMode,
    PrimeProfile,
};

#[test]
fn read_gpu_telemetry_parses_sysfs_fixture() {
    // Arrange
    let card = std::env::temp_dir().join("sigmaos_nv_card0");
    let _ = fs::remove_dir_all(&card);
    fs::create_dir_all(card.join("device/hwmon/hwmon0")).expect("create sysfs fixture");
    fs::write(card.join("device/vendor"), "0x10de\n").expect("write vendor");
    fs::write(card.join("device/hwmon/hwmon0/power1_cap"), "115000000\n").expect("write power");
    fs::write(card.join("device/hwmon/hwmon0/temp1_input"), "48000\n").expect("write temp");

    // Act
    let telemetry = read_gpu_telemetry(&card).expect("read telemetry succeeds");
    let _ = fs::remove_dir_all(&card);

    // Assert
    assert_eq!(telemetry.vendor_id, "0x10de");
    assert_eq!(telemetry.power_cap_mw, Some(115_000));
    assert_eq!(telemetry.temp_mc, Some(48_000));
}

#[test]
fn apply_profile_respects_dry_run_and_writes_on_apply() {
    // Arrange
    let out = std::env::temp_dir().join("sigmaos_nv_profile.conf");
    let _ = fs::remove_file(&out);

    // Act
    let dry = apply_profile(
        PrimeProfile::OnDemand,
        PowerMizerMode::PreferMaximum,
        Some(65),
        Some(&out),
        true,
    )
    .expect("dry run succeeds");
    let exists_dry = out.exists();
    let applied = apply_profile(
        PrimeProfile::OnDemand,
        PowerMizerMode::PreferMaximum,
        Some(65),
        Some(&out),
        false,
    )
    .expect("apply succeeds");
    let exists_apply = out.exists();
    let _ = fs::remove_file(&out);

    // Assert
    assert!(dry.contains("__NV_PRIME_RENDER_OFFLOAD"));
    assert!(!exists_dry);
    assert!(applied.contains("fan_target_percent = 65"));
    assert!(exists_apply);
}

#[test]
fn rejects_invalid_fan_and_path_traversal() {
    // Arrange
    let bad = Path::new("../etc/nvidia.conf");

    // Act
    let fan_err = apply_profile(
        PrimeProfile::Integrated,
        PowerMizerMode::Auto,
        Some(120),
        None,
        true,
    )
    .expect_err("fan > 100 must fail");
    let trav_err = validate_safe_path(bad).expect_err("traversal must fail");

    // Assert
    assert!(matches!(fan_err, GpuSettingsError::Validation(_)));
    assert!(matches!(trav_err, GpuSettingsError::UnsafePath(_)));
}
