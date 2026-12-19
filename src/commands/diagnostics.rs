use crate::commands::drive::get_block_devices;
use crate::utils::{command_exists, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::fs;
use std::process::Command;

/// Checks free disk space on mounted drives and finds the largest folders in your home directory.
pub fn check_disk() {
    println!("\n{}", "💾 Disk Space Overview".cyan().bold().underline());

    let devices = get_block_devices();
    let mounted: Vec<_> = devices
        .into_iter()
        .filter(|d| !d.mountpoint.is_empty() && d.mountpoint != "[SWAP]")
        .collect();

    if mounted.is_empty() {
        msg_warn("No mounted drives detected.");
    } else {
        for dev in &mounted {
            if let Ok(out) = Command::new("df").args(["-h", &dev.mountpoint]).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = text.lines().nth(1) {
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() >= 5 {
                        let pct_num: u32 = cols[4].trim_end_matches('%').parse().unwrap_or(0);
                        let pct_colored = if pct_num >= 90 {
                            cols[4].red().bold().to_string()
                        } else if pct_num >= 75 {
                            cols[4].yellow().bold().to_string()
                        } else {
                            cols[4].green().to_string()
                        };

                        println!(
                            "  {}. {:<20} ({:<16})  {} free of {} ({} used)",
                            dev.index.to_string().cyan().bold(),
                            dev.display_name().bold(),
                            dev.mountpoint,
                            cols[3].green(),
                            cols[1],
                            pct_colored
                        );
                    }
                }
            }
        }
    }

    // Check top space-consuming folders in ~/
    if let Some(home) = dirs::home_dir() {
        println!("\n{}", "Largest Folders in Your Home Directory (~):".bold());
        if let Ok(out) = Command::new("du")
            .args(["-sh", "--max-depth=1"])
            .arg(&home)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            let home_str = home.to_string_lossy().to_string();
            let mut folders: Vec<(String, String)> = Vec::new();

            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    let size = parts[0].to_string();
                    let path = parts[1..].join(" ");
                    if path == home_str {
                        continue;
                    }
                    let short_name = path.replacen(&home_str, "~", 1);
                    folders.push((size, short_name));
                }
            }

            // Sort roughly by unit suffix (G > M > K > B) and numeric value
            folders.sort_by(|a, b| parse_du_bytes(&b.0).cmp(&parse_du_bytes(&a.0)));

            for (size, name) in folders.iter().take(6) {
                println!("  • {:>8}  {}", size.yellow(), name);
            }
        }
    }
    println!(
        "\n{}",
        "💡 Run 'clean system' to free up old caches and unused packages.".dimmed()
    );
}

/// Displays recent system-level error messages since the last boot.
pub fn check_errors() {
    if !command_exists("journalctl") {
        msg_error("'journalctl' is not available on this system.");
        return;
    }

    msg_info("📋 Checking system logs for errors since last boot...");

    let Ok(out) = Command::new("journalctl")
        .args(["-p", "3", "-xb", "--no-pager", "-n", "25"])
        .output()
    else {
        msg_error("Failed to read system journal.");
        return;
    };

    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with("-- "))
        .collect();

    if lines.is_empty() {
        msg_success("No critical system errors recorded since boot.");
        return;
    }

    println!(
        "\n{}",
        format!("Recent System Errors ({} shown):", lines.len())
            .yellow()
            .bold()
            .underline()
    );
    for line in &lines {
        println!("  • {}", line);
    }
    println!(
        "\n{}",
        "💡 Note: Occasional driver or firmware warnings at boot are often harmless unless you notice actual problems."
            .dimmed()
    );
}

/// Scans `/proc` for frozen (uninterruptible I/O sleep) or zombie applications.
pub fn check_blocked() {
    msg_info("🧊 Scanning for frozen or unresponsive processes...");

    let Ok(entries) = fs::read_dir("/proc") else {
        msg_error("Could not read /proc filesystem.");
        return;
    };

    let mut frozen: Vec<(String, String, &'static str)> = Vec::new();

    for entry in entries.flatten() {
        let pid_str = entry.file_name().to_string_lossy().to_string();
        if !pid_str.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        let stat_path = entry.path().join("stat");
        let Ok(stat) = fs::read_to_string(&stat_path) else {
            continue;
        };

        // Format of /proc/[pid]/stat: "pid (comm) state ..."
        let Some(open_paren) = stat.find('(') else {
            continue;
        };
        let Some(close_paren) = stat.rfind(')') else {
            continue;
        };

        let comm = stat[open_paren + 1..close_paren].to_string();
        let rest = stat[close_paren + 1..].trim();
        let state = rest.split_whitespace().next().unwrap_or("");

        match state {
            "D" => frozen.push((pid_str, comm, "Waiting on stuck disk/network I/O")),
            "Z" => frozen.push((
                pid_str,
                comm,
                "Zombie process (finished, waiting on parent)",
            )),
            _ => {}
        }
    }

    if frozen.is_empty() {
        msg_success("No frozen or blocked system processes detected.");
        println!(
            "{}",
            "💡 If a specific app feels slow due to high RAM usage, run 'memwaste' to close it."
                .cyan()
        );
        return;
    }

    println!(
        "\n{}",
        "Blocked / Frozen Processes:".yellow().bold().underline()
    );
    for (pid, comm, reason) in &frozen {
        println!(
            "  • {} (PID {}) — {}",
            comm.bold(),
            pid.dimmed(),
            reason.yellow()
        );
    }
    println!();
}

fn parse_du_bytes(size_str: &str) -> u64 {
    let trimmed = size_str.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let (num_part, unit) = trimmed.split_at(trimmed.len().saturating_sub(1));
    let val: f64 = num_part.replace(',', ".").parse().unwrap_or(0.0);
    let mult = match unit.to_uppercase().as_str() {
        "G" => 1024.0 * 1024.0 * 1024.0,
        "M" => 1024.0 * 1024.0,
        "K" => 1024.0,
        _ => trimmed.replace(',', ".").parse::<f64>().unwrap_or(0.0),
    };
    (val * mult) as u64
}
