use serde::Serialize;
use std::process::Command;
use sysinfo::{Disks, System};

#[derive(Debug, Clone, Serialize)]
pub struct SystemTelemetry {
    pub cpu_usage_pct: f32,
    pub total_ram_gb: f64,
    pub used_ram_gb: f64,
    pub available_ram_gb: f64,
    pub disk_available_gb: f64,
    pub macos_memory_free_pct: Option<u8>,
    pub pressure_level: String,
}

fn read_macos_memory_free_pct() -> Option<u8> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("memory_pressure").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("System-wide memory free percentage:") {
                    let digits = rest.trim().trim_end_matches('%');
                    if let Ok(pct) = digits.parse::<u8>() {
                        return Some(pct);
                    }
                }
            }
        }
    }
    None
}

pub fn collect_telemetry() -> SystemTelemetry {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();

    let total_ram_gb = (sys.total_memory() as f64) / 1_073_741_824.0;
    let used_ram_gb = (sys.used_memory() as f64) / 1_073_741_824.0;
    let available_ram_gb = (sys.available_memory() as f64) / 1_073_741_824.0;
    let cpu_usage_pct = sys.global_cpu_usage();

    let disks = Disks::new_with_refreshed_list();
    let disk_available_gb = disks
        .list()
        .iter()
        .find(|d| d.mount_point() == std::path::Path::new("/"))
        .map(|d| (d.available_space() as f64) / 1_073_741_824.0)
        .unwrap_or(0.0);

    let macos_memory_free_pct = read_macos_memory_free_pct();
    let pressure_level = match macos_memory_free_pct {
        Some(pct) if pct < 15 => "Critical",
        Some(pct) if pct < 30 => "Warn",
        Some(_) => "Normal",
        None => {
            if available_ram_gb < 2.0 {
                "Warn"
            } else {
                "Normal"
            }
        }
    }
    .to_string();

    SystemTelemetry {
        cpu_usage_pct: (cpu_usage_pct * 10.0).round() / 10.0,
        total_ram_gb: (total_ram_gb * 100.0).round() / 100.0,
        used_ram_gb: (used_ram_gb * 100.0).round() / 100.0,
        available_ram_gb: (available_ram_gb * 100.0).round() / 100.0,
        disk_available_gb: (disk_available_gb * 10.0).round() / 10.0,
        macos_memory_free_pct,
        pressure_level,
    }
}
