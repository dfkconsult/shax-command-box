use crate::utils::{command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Installs an application from a local `.deb` file, APT, Flatpak, or Snap.
pub fn install_app(app_input: &str) {
    let trimmed = app_input.trim();
    if trimmed.is_empty() {
        msg_error("Please specify an app name or a .deb file path.");
        return;
    }

    // 1. Check if the input points to a local .deb package
    if trimmed.to_lowercase().ends_with(".deb") {
        install_local_deb(trimmed);
        return;
    }

    msg_info(&format!("🔍 Searching for '{}'...", trimmed));

    // 2. Try native package manager (APT)
    if command_exists("apt-cache") && apt_package_exists(trimmed) {
        if !ensure_sudo(&format!("install '{}'", trimmed)) {
            return;
        }
        msg_info(&format!("📦 Installing '{}' via APT...", trimmed));
        let status = Command::new("sudo")
            .args(["apt", "install", "-y", trimmed])
            .status();

        match status {
            Ok(s) if s.success() => {
                msg_success(&format!("'{}' has been installed.", trimmed));
            }
            _ => {
                msg_error(&format!("Failed to install '{}' via APT.", trimmed));
            }
        }
        return;
    }

    // 3. Try Flatpak (Flathub)
    if command_exists("flatpak") {
        if let Some((app_id, app_name)) = find_flatpak_candidate(trimmed) {
            msg_info(&format!(
                "📦 Installing '{}' ({}) via Flatpak...",
                app_name, app_id
            ));
            let status = Command::new("flatpak")
                .args(["install", "-y", "flathub", &app_id])
                .status();

            match status {
                Ok(s) if s.success() => {
                    msg_success(&format!("'{}' has been installed.", app_name));
                }
                _ => {
                    msg_error(&format!("Failed to install '{}' via Flatpak.", app_name));
                }
            }
            return;
        }
    }

    // 4. Fallback to Snap if available
    if command_exists("snap") && snap_package_exists(trimmed) {
        if !ensure_sudo(&format!("install '{}' via Snap", trimmed)) {
            return;
        }
        msg_info(&format!("📦 Installing '{}' via Snap...", trimmed));
        let status = Command::new("sudo")
            .args(["snap", "install", trimmed])
            .status();

        match status {
            Ok(s) if s.success() => {
                msg_success(&format!("'{}' has been installed.", trimmed));
            }
            _ => {
                msg_error(&format!("Failed to install '{}' via Snap.", trimmed));
            }
        }
        return;
    }

    msg_error(&format!(
        "No application matching '{}' was found in APT, Flatpak, or Snap.",
        trimmed
    ));
    println!(
        "{}",
        "💡 Check the spelling, or download a .deb installer and run 'install app <file.deb>'."
            .cyan()
    );
}

fn install_local_deb(raw_path: &str) {
    let expanded = expand_tilde(raw_path);
    if !expanded.exists() || !expanded.is_file() {
        msg_error(&format!("File '{}' not found.", expanded.display()));
        return;
    }

    // APT requires a path containing '/' (e.g., './file.deb') to treat it as a local file
    let normalized_path = if expanded.is_relative() && !raw_path.starts_with("./") {
        Path::new(".").join(&expanded)
    } else {
        expanded
    };

    if !ensure_sudo(&format!("install {}", normalized_path.display())) {
        return;
    }

    msg_info(&format!(
        "📦 Installing local package '{}'...",
        normalized_path.display()
    ));

    let status = Command::new("sudo")
        .args(["apt", "install", "-y"])
        .arg(&normalized_path)
        .status();

    match status {
        Ok(s) if s.success() => {
            msg_success("Local .deb package installed successfully.");
        }
        _ => {
            msg_warn(
                "Installation encountered an error. Attempting to resolve missing dependencies...",
            );
            let fix = Command::new("sudo")
                .args(["apt", "install", "-f", "-y"])
                .status();
            if fix.map(|s| s.success()).unwrap_or(false) {
                msg_success("Dependencies resolved and package installed.");
            } else {
                msg_error("Could not install the .deb package.");
            }
        }
    }
}

fn apt_package_exists(name: &str) -> bool {
    Command::new("apt-cache")
        .args(["show", name])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn find_flatpak_candidate(query: &str) -> Option<(String, String)> {
    let output = Command::new("flatpak")
        .args(["search", "--columns=application,name", query])
        .output()
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let query_lower = query.to_lowercase();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 2 {
            let app_id = parts[0].trim();
            let app_name = parts[1].trim();
            if app_id.eq_ignore_ascii_case(&query_lower)
                || app_name.eq_ignore_ascii_case(&query_lower)
                || app_name.to_lowercase().contains(&query_lower)
            {
                return Some((app_id.to_string(), app_name.to_string()));
            }
        }
    }
    None
}

fn snap_package_exists(name: &str) -> bool {
    Command::new("snap")
        .args(["info", name])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn expand_tilde(path_str: &str) -> PathBuf {
    if let Some(stripped) = path_str.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }
    PathBuf::from(path_str)
}
