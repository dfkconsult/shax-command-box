use crate::commands::drive::resolve_drive_mountpoint;
use crate::utils::{command_exists, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::process::Command;

/// Grants a Flatpak application filesystem access to a mounted drive.
pub fn allow_app_drive(app_query: &str, drive_query: &str) {
    if !command_exists("flatpak") {
        msg_error("Flatpak is not installed on this system.");
        return;
    }

    // 1. Resolve the drive's current mountpoint
    let Some((dev_name, mountpoint)) = resolve_drive_mountpoint(drive_query) else {
        msg_error(&format!(
            "Drive '{}' was not found or is currently not mounted.",
            drive_query
        ));
        println!(
            "{}",
            "💡 Run 'check drives' to see available drives, or 'mount drive <name>' first.".cyan()
        );
        return;
    };

    // 2. Find the matching Flatpak application ID
    let Ok(output) = Command::new("flatpak")
        .args(["list", "--app", "--columns=application,name"])
        .output()
    else {
        msg_error("Failed to query installed Flatpak applications.");
        return;
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let query_lower = app_query.to_lowercase();
    let mut matches: Vec<(String, String)> = Vec::new();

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

    if matches.is_empty() {
        msg_error(&format!(
            "No installed Flatpak app matching '{}' was found.",
            app_query
        ));
        msg_warn("Note: Traditional APT/Snap apps already have normal drive access without this command.");
        return;
    }

    if matches.len() > 1 {
        msg_warn(&format!(
            "Multiple Flatpak apps match '{}'. Please be more specific:",
            app_query
        ));
        for (id, name) in &matches {
            println!("  • {} ({})", name.bold(), id.cyan());
        }
        return;
    }

    let (app_id, app_name) = &matches[0];
    let filesystem_arg = format!("--filesystem={}", mountpoint);

    msg_info(&format!(
        "🔓 Granting '{}' ({}) access to drive {} ({})...",
        app_name, app_id, dev_name, mountpoint
    ));

    let status = Command::new("flatpak")
        .args(["override", "--user", &filesystem_arg, app_id])
        .status();

    match status {
        Ok(s) if s.success() => {
            msg_success(&format!(
                "'{}' can now read and write files on '{}'.",
                app_name, mountpoint
            ));
            println!(
                "{}",
                "💡 Restart the app if it is currently open for changes to take effect.".dimmed()
            );
        }
        _ => {
            msg_error("Failed to apply Flatpak filesystem override.");
        }
    }
}
