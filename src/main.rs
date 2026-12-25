#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS GPU driver configuration & PRIME offload CLI (`sigmaos-nvidia-settings`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_nvidia_settings_lib::{
    apply_profile, read_gpu_telemetry, GpuSettingsError, PowerMizerMode, PrimeProfile,
};

fn print_usage() {
    println!(
        "sigmaos-nvidia-settings — SigmaOS GPU driver & PRIME profile manager\n\
         \n\
         USAGE:\n\
         \tsigmaos-nvidia-settings [--json] [--dry-run|--apply] <COMMAND> [OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \ttelemetry --card <sysfs_dir>\n\
         \tset --prime <integrated|on-demand|performance> [--power <adaptive|maximum|auto>] [--fan <0..100>] [--out <path>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, GpuSettingsError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "telemetry" => {
            let card = flag_value(rest, "--card")
                .ok_or_else(|| GpuSettingsError::Validation("missing --card".into()))?;
            let t = read_gpu_telemetry(&PathBuf::from(card))?;
            if json_mode {
                Ok(format!(
                    "{{\"vendor_id\":\"{}\",\"power_cap_mw\":{},\"temp_mc\":{}}}",
                    json_escape(&t.vendor_id),
                    t.power_cap_mw
                        .map_or_else(|| "null".into(), |v| v.to_string()),
                    t.temp_mc.map_or_else(|| "null".into(), |v| v.to_string())
                ))
            } else {
                Ok(format!(
                    "vendor={} power_cap_mw={:?} temp_mc={:?}",
                    t.vendor_id, t.power_cap_mw, t.temp_mc
                ))
            }
        }
        "set" => {
            let prime = PrimeProfile::parse(
                &flag_value(rest, "--prime").unwrap_or_else(|| "on-demand".into()),
            )?;
            let power = PowerMizerMode::parse(
                &flag_value(rest, "--power").unwrap_or_else(|| "adaptive".into()),
            )?;
            let fan = match flag_value(rest, "--fan") {
                Some(raw) => Some(raw.parse::<u8>().map_err(|_| {
                    GpuSettingsError::Validation(format!("invalid fan percentage '{raw}'"))
                })?),
                None => None,
            };
            let out = flag_value(rest, "--out").map(PathBuf::from);
            let rendered = apply_profile(prime, power, fan, out.as_deref(), dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"prime\":\"{}\",\"power_code\":{},\"dry_run\":{},\"config\":\"{}\"}}",
                    prime.as_str(),
                    power.code(),
                    dry_run,
                    json_escape(&rendered)
                ))
            } else {
                Ok(rendered)
            }
        }
        other => Err(GpuSettingsError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
