use crate::utils::{
    ask_confirmation, command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn,
};
use colored::*;
use std::process::{Command, Stdio};

/// Essential system packages that must not be removed by beginners.
const PROTECTED_PACKAGES: &[&str] = &[
    "apt",
    "dpkg",
    "sudo",
    "systemd",
    "bash",
    "coreutils",
    "gnome-shell",
    "plasmashell",
    "cinnamon",
    "ubuntu-desktop",
    "linux-generic",
    "xorg",
    "wayland",
];

/// Completely removes an application (APT, Flatpak, or Snap) including configuration leftovers.
pub fn remove_app(app_input: &str) {
    let trimmed = app_input.trim();
    if trimmed.is_empty() {
        msg_error("Please specify the name of the application to remove.");
        return;
    }

    let lower = trimmed.to_lowercase();
    if PROTECTED_PACKAGES.iter().any(|p| *p == lower) || lower.starts_with("linux-image") {
        msg_error(&format!(
            "'{}' is an essential system component and cannot be removed.",
            trimmed
        ));
        return;
    }

    msg_info(&format!("🔍 Searching for installed app '{}'...", trimmed));

    // 1. Check installed APT packages
    if command_exists("dpkg") && is_apt_installed(trimmed) {
        if !ask_confirmation(&format!(
            "Completely remove '{}' including its configuration files?",
            trimmed
        )) {
            msg_warn("Removal cancelled.");
            return;
        }

        if !ensure_sudo(&format!("remove '{}'", trimmed)) {
            return;
        }

        msg_info(&format!("🗑️ Removing '{}' via APT...", trimmed));
        let status = Command::new("sudo")
            .args(["apt", "purge", "-y", trimmed])
            .status();

        if status.map(|s| s.success()).unwrap_or(false) {
            msg_info("🧹 Cleaning up unused dependencies...");
            let _ = Command::new("sudo")
                .args(["apt", "autoremove", "-y"])
                .status();
            msg_success(&format!("'{}' has been completely removed.", trimmed));
        } else {
            msg_error(&format!("Failed to remove '{}' via APT.", trimmed));
        }
        return;
    }

    // 2. Check installed Flatpak applications
    if command_exists("flatpak") {
        let matches = find_installed_flatpaks(trimmed);
        if matches.len() == 1 {
            let (app_id, app_name) = &matches[0];
            if !ask_confirmation(&format!(
                "Remove Flatpak app '{}' ({}) including app data?",
                app_name, app_id
            )) {
                msg_warn("Removal cancelled.");
                return;
            }

            msg_info(&format!("🗑️ Removing '{}' via Flatpak...", app_name));
            let status = Command::new("flatpak")
                .args(["uninstall", "-y", "--delete-data", app_id])
                .status();

            if status.map(|s| s.success()).unwrap_or(false) {
                let _ = Command::new("flatpak")
                    .args(["uninstall", "--unused", "-y"])
                    .status();
                msg_success(&format!("'{}' has been completely removed.", app_name));
            } else {
                msg_error(&format!("Failed to remove '{}' via Flatpak.", app_name));
            }
            return;
        } else if matches.len() > 1 {
            msg_warn(&format!(
                "Multiple installed Flatpak apps match '{}'. Please be more specific:",
                trimmed
            ));
            for (id, name) in &matches {
                println!("  • {} ({})", name.bold(), id.cyan());
            }
            return;
        }
    }

    // 3. Check installed Snap packages
    if command_exists("snap") && is_snap_installed(trimmed) {
        if !ask_confirmation(&format!("Remove Snap app '{}'?", trimmed)) {
            msg_warn("Removal cancelled.");
            return;
        }

        if !ensure_sudo(&format!("remove '{}' via Snap", trimmed)) {
            return;
        }

        msg_info(&format!("🗑️ Removing '{}' via Snap...", trimmed));
        let status = Command::new("sudo")
            .args(["snap", "remove", "--purge", trimmed])
            .status();

        if status.map(|s| s.success()).unwrap_or(false) {
            msg_success(&format!("'{}' has been completely removed.", trimmed));
        } else {
            msg_error(&format!("Failed to remove '{}' via Snap.", trimmed));
        }
        return;
    }

    msg_error(&format!(
        "No installed application matching '{}' was found.",
        trimmed
    ));
}

fn is_apt_installed(name: &str) -> bool {
    Command::new("dpkg")
        .args(["-s", name])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn find_installed_flatpaks(query: &str) -> Vec<(String, String)> {
    let Ok(output) = Command::new("flatpak")
        .args(["list", "--app", "--columns=application,name"])
        .output()
    else {
        return Vec::new();
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let query_lower = query.to_lowercase();
    let mut matches = Vec::new();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 2 {
            let app_id = parts[0].trim();
            let app_name = parts[1].trim();
            if app_id.to_lowercase().contains(&query_lower)
                || app_name.to_lowercase().contains(&query_lower)
            {
                matches.push((app_id.to_string(), app_name.to_string()));
            }
        }
    }
    matches
}

fn is_snap_installed(name: &str) -> bool {
    Command::new("snap")
        .args(["list", name])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
