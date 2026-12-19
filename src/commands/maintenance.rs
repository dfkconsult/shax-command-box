use crate::utils::{
    ask_confirmation, command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn,
};
use colored::*;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

/// Updates the operating system and all installed Flatpak / Snap applications.
pub fn update_system() {
    if !ensure_sudo("update system packages") {
        return;
    }

    msg_info("🔄 Refreshing package lists and installing system updates...");
    let apt_update = Command::new("sudo").args(["apt", "update"]).status();
    if !apt_update.map(|s| s.success()).unwrap_or(false) {
        msg_error("Failed to refresh package lists. Check your internet connection.");
        return;
    }

    let apt_upgrade = Command::new("sudo").args(["apt", "upgrade", "-y"]).status();

    if apt_upgrade.map(|s| s.success()).unwrap_or(false) {
        msg_success("System packages updated.");
    } else {
        msg_warn("Some system packages could not be updated. Try running 'repair system'.");
    }

    if command_exists("flatpak") {
        msg_info("📦 Updating Flatpak applications...");
        let fp = Command::new("flatpak").args(["update", "-y"]).status();
        if fp.map(|s| s.success()).unwrap_or(false) {
            msg_success("Flatpak applications updated.");
        } else {
            msg_warn("Flatpak update reported warnings.");
        }
    }

    if command_exists("snap") {
        msg_info("📦 Updating Snap applications...");
        let snap = Command::new("sudo").args(["snap", "refresh"]).status();
        if snap.map(|s| s.success()).unwrap_or(false) {
            msg_success("Snap applications updated.");
        } else {
            msg_warn("Snap refresh reported warnings.");
        }
    }

    if Path::new("/var/run/reboot-required").exists() {
        println!(
            "\n{}",
            "⚠ A system reboot is recommended to finish installing kernel/system updates."
                .yellow()
                .bold()
        );
    }
}

/// Cleans unused packages, caches, old logs, thumbnails, and optionally the user trash.
pub fn clean_system() {
    if !ensure_sudo("clean system caches and unused packages") {
        return;
    }

    msg_info("🧹 Removing unused packages and old package caches...");
    let _ = Command::new("sudo")
        .args(["apt", "autoremove", "-y"])
        .status();
    let _ = Command::new("sudo").args(["apt", "autoclean"]).status();

    msg_info("🧹 Trimming system logs older than 7 days...");
    let _ = Command::new("sudo")
        .args(["journalctl", "--vacuum-time=7d"])
        .status();

    if command_exists("flatpak") {
        msg_info("🧹 Removing unused Flatpak runtimes...");
        let _ = Command::new("flatpak")
            .args(["uninstall", "--unused", "-y"])
            .status();
    }

    // Clean thumbnail cache in ~/.cache/thumbnails
    if let Some(cache_dir) = dirs::cache_dir() {
        let thumb_dir = cache_dir.join("thumbnails");
        if thumb_dir.exists() {
            let _ = fs::remove_dir_all(&thumb_dir);
            let _ = fs::create_dir_all(&thumb_dir);
        }
    }

    msg_success("System caches, logs, and unused packages cleaned.");

    // Ask before emptying the user's trash bin
    if let Some(data_dir) = dirs::data_local_dir() {
        let trash_files = data_dir.join("Trash/files");
        let trash_info = data_dir.join("Trash/info");
        if trash_files.exists()
            && fs::read_dir(&trash_files)
                .map(|mut d| d.next().is_some())
                .unwrap_or(false)
        {
            if ask_confirmation("Empty your user Trash bin as well?") {
                let _ = fs::remove_dir_all(&trash_files);
                let _ = fs::remove_dir_all(&trash_info);
                let _ = fs::create_dir_all(&trash_files);
                let _ = fs::create_dir_all(&trash_info);
                msg_success("Trash bin emptied.");
            }
        }
    }
}

/// Configures the hardware clock to local time to fix clock offsets in Windows/Linux dual-boot setups.
pub fn fix_time() {
    if !command_exists("timedatectl") {
        msg_error("'timedatectl' is not available on this system.");
        return;
    }

    if !ensure_sudo("adjust system clock settings for dual-boot") {
        return;
    }

    msg_info(
        "🕒 Synchronizing clock and setting hardware RTC to local time (Windows-compatible)...",
    );

    let rtc_status = Command::new("sudo")
        .args(["timedatectl", "set-local-rtc", "1", "--adjust-system-clock"])
        .status();

    let _ = Command::new("sudo")
        .args(["timedatectl", "set-ntp", "true"])
        .status();

    if rtc_status.map(|s| s.success()).unwrap_or(false) {
        msg_success("Dual-boot clock fix applied! Windows and Linux will now show the same time.");
    } else {
        msg_error("Failed to update hardware clock settings.");
    }
}

/// Lists installed desktop applications that appear unused for more than 60 days.
pub fn show_least_used_apps() {
    msg_info("📊 Checking installed desktop applications for unused programs...");

    let app_dir = Path::new("/usr/share/applications");
    let Ok(entries) = fs::read_dir(app_dir) else {
        msg_error("Could not read /usr/share/applications.");
        return;
    };

    let threshold = Duration::from_secs(60 * 24 * 60 * 60); // 60 days
    let now = SystemTime::now();
    let mut unused_apps: Vec<(String, u64)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        // Skip hidden/system entries
        if content.contains("NoDisplay=true") || content.contains("Hidden=true") {
            continue;
        }

        let mut app_name = None;
        let mut exec_bin = None;

        for line in content.lines() {
            if line.starts_with("Name=") && app_name.is_none() {
                app_name = Some(line.trim_start_matches("Name=").trim().to_string());
            } else if line.starts_with("Exec=") && exec_bin.is_none() {
                let raw_exec = line.trim_start_matches("Exec=").trim();
                let bin = raw_exec.split_whitespace().next().unwrap_or("");
                if !bin.is_empty() {
                    exec_bin = Some(bin.to_string());
                }
            }
        }

        let (Some(name), Some(bin)) = (app_name, exec_bin) else {
            continue;
        };

        let bin_path = if bin.starts_with('/') {
            std::path::PathBuf::from(&bin)
        } else {
            std::path::PathBuf::from("/usr/bin").join(&bin)
        };

        if let Ok(meta) = fs::metadata(&bin_path) {
            if let Ok(accessed) = meta.accessed() {
                if let Ok(age) = now.duration_since(accessed) {
                    if age > threshold {
                        let days = age.as_secs() / (24 * 60 * 60);
                        unused_apps.push((name, days));
                    }
                }
            }
        }
    }

    unused_apps.sort_by(|a, b| b.1.cmp(&a.1));
    unused_apps.dedup_by(|a, b| a.0 == b.0);

    if unused_apps.is_empty() {
        msg_success("No long-unused desktop apps detected (or access timestamps are disabled).");
        return;
    }

    println!("\n{}", "Apps Not Used in Over 60 Days:".bold().underline());
    for (name, days) in unused_apps.iter().take(15) {
        println!("  • {:<28} (last used ~{} days ago)", name.bold(), days);
    }
    println!(
        "\n{}",
        "💡 To remove any of these, run 'remove app <name>'.".cyan()
    );
}

/// Displays recent commands from the history file and lets the user re-run one by number.
pub fn show_interactive_history(history_path: &Path) -> Option<String> {
    let Ok(content) = fs::read_to_string(history_path) else {
        msg_warn("No command history available yet.");
        return None;
    };

    let mut recent: Vec<String> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("history")
            || trimmed.starts_with("__")
        {
            continue;
        }
        if recent.last().map(|last| last != trimmed).unwrap_or(true) {
            recent.push(trimmed.to_string());
        }
    }

    let tail: Vec<String> = recent
        .into_iter()
        .rev()
        .take(15)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    if tail.is_empty() {
        msg_warn("Command history is empty.");
        return None;
    }

    println!("\n{}", "Recent Commands:".bold().underline());
    for (idx, cmd) in tail.iter().enumerate() {
        println!("  {}. {}", (idx + 1).to_string().cyan().bold(), cmd);
    }

    print!(
        "\n{} ",
        "Enter number to repeat a command, or press Enter to cancel:"
            .cyan()
            .bold()
    );
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return None;
    }

    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let Ok(num) = trimmed.parse::<usize>() else {
        msg_warn("Invalid number.");
        return None;
    };

    if num == 0 || num > tail.len() {
        msg_warn("Number out of range.");
        return None;
    }

    let selected = tail[num - 1].clone();
    println!("{} {}\n", "▶ Re-running:".dimmed(), selected.bold());
    Some(selected)
}
