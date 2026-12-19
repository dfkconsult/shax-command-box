use crate::utils::{command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Displays a beginner-friendly overview of CPU, GPU, RAM, motherboard, Wi-Fi, storage, and temperatures.
pub fn check_hardware() {
    println!(
        "\n{}",
        "🖥️  Hardware & Sensors Overview".cyan().bold().underline()
    );

    // 1. Motherboard / Laptop Model (via DMI sysfs)
    let board_vendor = read_dmi_field("board_vendor")
        .or_else(|| read_dmi_field("sys_vendor"))
        .unwrap_or_default();
    let board_name = read_dmi_field("board_name")
        .or_else(|| read_dmi_field("product_name"))
        .unwrap_or_default();

    if !board_vendor.is_empty() || !board_name.is_empty() {
        let combined = format!("{} {}", board_vendor, board_name)
            .trim()
            .to_string();
        println!("  Motherboard:  {}", combined);
    }

    // 2. CPU Model & Logical Core Count
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        let model = cpuinfo
            .lines()
            .find(|l| l.starts_with("model name"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let threads = cpuinfo
            .lines()
            .filter(|l| l.starts_with("processor"))
            .count();

        if threads > 0 {
            println!("  CPU:          {} ({} threads)", model.bold(), threads);
        } else {
            println!("  CPU:          {}", model.bold());
        }
    }

    // 3. RAM Usage
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        let mut total_kb: u64 = 0;
        let mut avail_kb: u64 = 0;

        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total_kb = parse_meminfo_kb(rest);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                avail_kb = parse_meminfo_kb(rest);
            }
        }

        if total_kb > 0 {
            let total_gb = total_kb as f64 / 1024.0 / 1024.0;
            let used_gb = (total_kb.saturating_sub(avail_kb)) as f64 / 1024.0 / 1024.0;
            let pct = ((used_gb / total_gb) * 100.0).round() as u32;
            println!(
                "  Memory (RAM): {:.1} GB used of {:.1} GB ({}%)",
                used_gb, total_gb, pct
            );
        }
    }

    // 4. GPU & Wi-Fi Adapter via lspci
    if command_exists("lspci") {
        if let Ok(out) = Command::new("lspci").output() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                if line.contains("VGA compatible controller")
                    || line.contains("3D controller")
                    || line.contains("Display controller")
                {
                    let gpu_name = clean_pci_device_name(line);
                    println!("  Graphics:     {}", gpu_name);
                } else if line.contains("Network controller") {
                    let wifi_name = clean_pci_device_name(line);
                    println!("  Wi-Fi Card:   {}", wifi_name);
                }
            }
        }
    }

    // 5. Physical Storage Drives (SSDs / HDDs / USB sticks)
    if let Ok(out) = Command::new("lsblk")
        .args(["-d", "-n", "-o", "NAME,MODEL,SIZE,TYPE"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut disks = Vec::new();
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.last() == Some(&"disk") && parts.len() >= 3 {
                let name = parts[0];
                if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("zram") {
                    continue;
                }
                let size = parts[parts.len() - 2];
                let model = if parts.len() > 3 {
                    parts[1..parts.len() - 2].join(" ")
                } else {
                    format!("Drive ({})", name)
                };
                disks.push(format!("{} ({})", model, size));
            }
        }

        if !disks.is_empty() {
            println!("  Storage:      {}", disks.join(", "));
        }
    }

    // 6. Human-Readable Temperatures
    println!("\n{}", "Temperatures:".bold());
    let mut grouped_temps: BTreeMap<String, f64> = BTreeMap::new();

    // Read thermal zones and translate kernel names to plain English
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("thermal_zone") {
                continue;
            }

            let path = entry.path();
            let raw_type = fs::read_to_string(path.join("type"))
                .unwrap_or_default()
                .trim()
                .to_string();

            if let Ok(temp_str) = fs::read_to_string(path.join("temp")) {
                if let Ok(millideg) = temp_str.trim().parse::<i64>() {
                    let celsius = millideg as f64 / 1000.0;
                    if celsius > 0.0 && celsius < 130.0 {
                        let friendly = translate_sensor_name(&raw_type);
                        // Keep highest reading if multiple zones map to the same friendly component
                        grouped_temps
                            .entry(friendly)
                            .and_modify(|t| {
                                if celsius > *t {
                                    *t = celsius;
                                }
                            })
                            .or_insert(celsius);
                    }
                }
            }
        }
    }

    // Also scan /sys/class/hwmon for GPU / NVMe SSD temperatures often missed by thermal_zone
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let path = entry.path();
            let raw_name = fs::read_to_string(path.join("name"))
                .unwrap_or_default()
                .trim()
                .to_string();

            if let Ok(temp_str) = fs::read_to_string(path.join("temp1_input")) {
                if let Ok(millideg) = temp_str.trim().parse::<i64>() {
                    let celsius = millideg as f64 / 1000.0;
                    if celsius > 0.0 && celsius < 130.0 {
                        let friendly = translate_sensor_name(&raw_name);
                        grouped_temps
                            .entry(friendly)
                            .and_modify(|t| {
                                if celsius > *t {
                                    *t = celsius;
                                }
                            })
                            .or_insert(celsius);
                    }
                }
            }
        }
    }

    if grouped_temps.is_empty() {
        println!(
            "  {}",
            "No temperature sensors reported by the system.".dimmed()
        );
    } else {
        for (label, celsius) in &grouped_temps {
            let temp_colored = if *celsius >= 85.0 {
                format!("{:.1} °C (High!)", celsius)
                    .red()
                    .bold()
                    .to_string()
            } else if *celsius >= 70.0 {
                format!("{:.1} °C (Warm)", celsius).yellow().to_string()
            } else {
                format!("{:.1} °C (Normal)", celsius).green().to_string()
            };
            println!("  • {:<24} {}", label, temp_colored);
        }
    }
    println!();
}

/// Translates cryptic Linux kernel sensor names into plain-English hardware labels.
fn translate_sensor_name(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("pkg_temp")
        || lower.contains("coretemp")
        || lower.contains("k10temp")
        || lower.contains("cpu")
    {
        "Processor (CPU)".to_string()
    } else if lower.contains("amdgpu")
        || lower.contains("nouveau")
        || lower.contains("nvidia")
        || lower.contains("radeon")
        || lower.contains("gpu")
    {
        "Graphics Card (GPU)".to_string()
    } else if lower.contains("nvme") {
        "NVMe SSD".to_string()
    } else if lower.contains("iwlwifi")
        || lower.contains("mt79")
        || lower.contains("rtw")
        || lower.contains("ath")
    {
        "Wi-Fi Adapter".to_string()
    } else if lower.contains("acpitz") || lower.contains("pch") || lower.contains("acpi") {
        "Motherboard / System".to_string()
    } else if lower.contains("bat") {
        "Battery".to_string()
    } else {
        format!("Sensor ({})", raw)
    }
}

fn clean_pci_device_name(lspci_line: &str) -> String {
    let raw = lspci_line
        .splitn(3, ':')
        .nth(2)
        .unwrap_or(lspci_line)
        .trim();
    // Strip trailing "(rev xx)" noise for beginners
    if let Some(idx) = raw.rfind("(rev ") {
        raw[..idx].trim().to_string()
    } else {
        raw.to_string()
    }
}

fn read_dmi_field(field: &str) -> Option<String> {
    let path = Path::new("/sys/class/dmi/id").join(field);
    let val = fs::read_to_string(path).ok()?.trim().to_string();
    if val.is_empty()
        || val.eq_ignore_ascii_case("To be filled by O.E.M.")
        || val.eq_ignore_ascii_case("Default string")
        || val.eq_ignore_ascii_case("Not Specified")
    {
        None
    } else {
        Some(val)
    }
}

/// Checks battery charge level, charging state, remaining runtime, and battery health.
pub fn check_battery() {
    let power_dir = Path::new("/sys/class/power_supply");
    let mut found_battery = false;

    if let Ok(entries) = fs::read_dir(power_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("BAT") {
                continue;
            }

            found_battery = true;
            let bat_path = entry.path();

            let status = fs::read_to_string(bat_path.join("status"))
                .unwrap_or_else(|_| "Unknown".to_string())
                .trim()
                .to_string();

            let capacity: u32 = fs::read_to_string(bat_path.join("capacity"))
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);

            println!(
                "\n{}",
                format!("🔋 Battery Status ({}):", name)
                    .cyan()
                    .bold()
                    .underline()
            );

            let cap_colored = if capacity <= 20 {
                format!("{}%", capacity).red().bold().to_string()
            } else if capacity <= 50 {
                format!("{}%", capacity).yellow().bold().to_string()
            } else {
                format!("{}%", capacity).green().bold().to_string()
            };

            println!("  Charge level:  {}", cap_colored);
            println!("  State:         {}", status);

            let full_now = read_sysfs_u64(&bat_path.join("energy_full"))
                .or_else(|| read_sysfs_u64(&bat_path.join("charge_full")));
            let full_design = read_sysfs_u64(&bat_path.join("energy_full_design"))
                .or_else(|| read_sysfs_u64(&bat_path.join("charge_full_design")));

            if let (Some(now), Some(design)) = (full_now, full_design) {
                if design > 0 {
                    let health_pct = ((now as f64 / design as f64) * 100.0).min(100.0);
                    let health_str = if health_pct >= 80.0 {
                        format!("{:.0}% (Good)", health_pct).green().to_string()
                    } else if health_pct >= 60.0 {
                        format!("{:.0}% (Fair — noticeable wear)", health_pct)
                            .yellow()
                            .to_string()
                    } else {
                        format!("{:.0}% (Degraded — consider replacement)", health_pct)
                            .red()
                            .to_string()
                    };
                    println!("  Battery health: {}", health_str);
                }
            }
        }
    }

    if !found_battery {
        msg_info("🔌 No battery detected (this appears to be a desktop PC).");
        return;
    }

    if command_exists("upower") {
        if let Ok(out) = Command::new("upower")
            .args(["-i", "/org/freedesktop/UPower/devices/DisplayDevice"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("time to empty:") || trimmed.starts_with("time to full:") {
                    println!("  Estimate:      {}", trimmed);
                }
            }
        }
    }
    println!();
}

/// Automatically detects and installs recommended proprietary drivers (NVIDIA, Wi-Fi, etc.).
pub fn install_drivers() {
    if !command_exists("ubuntu-drivers") {
        msg_info(
            "ℹ️  Automatic driver manager ('ubuntu-drivers') is not used on this distribution.",
        );
        println!(
            "{}",
            "💡 On Debian, Fedora, or Arch-based systems, hardware drivers are updated automatically via 'update system'."
                .cyan()
        );
        return;
    }

    msg_info("🔍 Scanning hardware for recommended drivers...");
    if let Ok(out) = Command::new("ubuntu-drivers").arg("devices").output() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        if stdout.trim().is_empty() {
            msg_success("No additional proprietary drivers are needed for your hardware.");
            return;
        }
        println!("{}", stdout.trim());
    }

    if !ensure_sudo("install recommended hardware drivers") {
        return;
    }

    msg_info("📦 Installing recommended drivers...");
    let status = Command::new("sudo")
        .args(["ubuntu-drivers", "autoinstall"])
        .status();

    match status {
        Ok(s) if s.success() => {
            msg_success("Drivers installed successfully.");
            msg_warn("Please reboot your computer to activate the new drivers.");
        }
        _ => {
            msg_error(
                "Driver installation failed. Run 'repair system' or 'check errors' for details.",
            );
        }
    }
}

fn parse_meminfo_kb(rest: &str) -> u64 {
    rest.split_whitespace()
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

fn read_sysfs_u64(path: &Path) -> Option<u64> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
}
