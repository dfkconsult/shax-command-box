use crate::utils::{msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

struct AppMemoryGroup {
    name: String,
    pids: Vec<u32>,
    total_kb: u64,
}

/// Core desktop/system daemons that should never be offered as kill targets to beginners.
const PROTECTED_PROCESSES: &[&str] = &[
    "scb",
    "systemd",
    "kwin_x11",
    "kwin_wayland",
    "mutter",
    "cinnamon",
    "xfwm4",
    "Xorg",
    "Xwayland",
    "dbus-daemon",
    "gnome-shell",
    "gnome-session",
    "gnome-settings-daemon",
    "xdg-desktop-portal-gnome",
    "plasmashell",
    "kded6",
    "plasma-session",
    "startplasma-wayland",
    "cosmic-comp",
    "cosmic-panel",
    "cosmic-settings-daemon",
    "cosmic-session",
];

/// Identifies the top 3 RAM-consuming user applications (using PSS/RSS) and offers to close them.
pub fn check_memwaste() {
    msg_info("🧠 Analyzing memory usage per application...");

    let current_uid = unsafe { libc::geteuid() };
    let own_pid = std::process::id();
    let mut groups: HashMap<String, AppMemoryGroup> = HashMap::new();

    let Ok(proc_entries) = fs::read_dir("/proc") else {
        msg_error("Could not read /proc filesystem.");
        return;
    };

    for entry in proc_entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().to_string();
        let Ok(pid) = file_name.parse::<u32>() else {
            continue;
        };

        if pid == own_pid {
            continue;
        }

        let proc_path = entry.path();

        // Filter to processes owned by the current user
        if let Ok(meta) = fs::metadata(&proc_path) {
            use std::os::unix::fs::MetadataExt;
            if meta.uid() != current_uid {
                continue;
            }
        } else {
            continue;
        }

        let comm = fs::read_to_string(proc_path.join("comm"))
            .unwrap_or_default()
            .trim()
            .to_string();

        if comm.is_empty()
            || PROTECTED_PROCESSES
                .iter()
                .any(|p| p.eq_ignore_ascii_case(&comm))
        {
            continue;
        }

        let mem_kb = read_process_memory_kb(&proc_path);
        if mem_kb == 0 {
            continue;
        }

        let app_label = normalize_app_name(&comm);
        let group = groups
            .entry(app_label.clone())
            .or_insert_with(|| AppMemoryGroup {
                name: app_label,
                pids: Vec::new(),
                total_kb: 0,
            });
        group.pids.push(pid);
        group.total_kb += mem_kb;
    }

    let mut sorted: Vec<AppMemoryGroup> = groups.into_values().collect();
    sorted.sort_by(|a, b| b.total_kb.cmp(&a.total_kb));

    let top3: Vec<AppMemoryGroup> = sorted.into_iter().take(3).collect();

    if top3.is_empty() {
        msg_success("No heavy user applications detected.");
        return;
    }

    println!(
        "\n{}",
        "Top 3 Memory-Consuming Applications:".bold().underline()
    );
    for (idx, app) in top3.iter().enumerate() {
        let mb = app.total_kb as f64 / 1024.0;
        let mem_str = if mb >= 1024.0 {
            format!("{:.2} GB", mb / 1024.0)
        } else {
            format!("{:.0} MB", mb)
        };
        println!(
            "  {}. {:<24} {} ({} process{})",
            (idx + 1).to_string().cyan().bold(),
            app.name.bold(),
            mem_str.yellow(),
            app.pids.len(),
            if app.pids.len() == 1 { "" } else { "es" }
        );
    }

    print!(
        "\n{} ",
        "Enter number (1-3) to close an app, or press Enter to cancel:"
            .cyan()
            .bold()
    );
    let _ = io::stdout().flush();

    let mut choice = String::new();
    if io::stdin().read_line(&mut choice).is_err() {
        return;
    }

    let trimmed = choice.trim();
    if trimmed.is_empty() {
        return;
    }

    let Ok(num) = trimmed.parse::<usize>() else {
        msg_warn("Invalid input. No application was closed.");
        return;
    };

    if num == 0 || num > top3.len() {
        msg_warn("Number out of range. No application was closed.");
        return;
    }

    let target = &top3[num - 1];
    msg_info(&format!("Closing '{}'...", target.name));

    // 1. Send graceful SIGTERM first so apps can clean up safely
    for pid in &target.pids {
        let _ = Command::new("kill")
            .args(["-15", &pid.to_string()])
            .status();
    }

    thread::sleep(Duration::from_millis(800));

    // 2. Force-kill (SIGKILL) any remaining stubborn child processes
    for pid in &target.pids {
        if std::path::Path::new(&format!("/proc/{}", pid)).exists() {
            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
        }
    }

    msg_success(&format!("'{}' has been closed.", target.name));
}

/// Reads Proportional Set Size (PSS) from `smaps_rollup` if available, falling back to RSS.
fn read_process_memory_kb(proc_path: &std::path::Path) -> u64 {
    if let Ok(rollup) = fs::read_to_string(proc_path.join("smaps_rollup")) {
        for line in rollup.lines() {
            if let Some(rest) = line.strip_prefix("Pss:") {
                if let Some(num_str) = rest.split_whitespace().next() {
                    if let Ok(kb) = num_str.parse::<u64>() {
                        return kb;
                    }
                }
            }
        }
    }

    if let Ok(status) = fs::read_to_string(proc_path.join("status")) {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(num_str) = rest.split_whitespace().next() {
                    if let Ok(kb) = num_str.parse::<u64>() {
                        return kb;
                    }
                }
            }
        }
    }

    0
}

/// Groups helper/renderer subprocesses under their main application name.
fn normalize_app_name(comm: &str) -> String {
    let lower = comm.to_lowercase();
    if lower.contains("firefox")
        || lower.contains("isolated web")
        || lower.contains("privileged cont")
        || lower.contains("webextensions")
        || lower == "rdd process"
        || lower == "socket process"
        || lower == "utility process"
    {
        "Firefox".to_string()
    } else if lower.contains("chrome") {
        "Google Chrome".to_string()
    } else if lower.contains("chromium") {
        "Chromium".to_string()
    } else if lower.contains("brave") {
        "Brave Browser".to_string()
    } else if lower.contains("code") {
        "VS Code".to_string()
    } else if lower.contains("discord") {
        "Discord".to_string()
    } else if lower.contains("steam") {
        "Steam".to_string()
    } else if lower.contains("thunderbird") {
        "Thunderbird".to_string()
    } else {
        comm.to_string()
    }
}
