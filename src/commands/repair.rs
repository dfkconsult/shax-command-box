use crate::utils::{
    ask_confirmation, command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn,
};
use colored::*;
use std::fs;
use std::path::Path;
use std::process::Command;

const APT_LOCKS: &[&str] = &[
    "/var/lib/dpkg/lock-frontend",
    "/var/lib/dpkg/lock",
    "/var/cache/apt/archives/lock",
    "/var/lib/apt/lists/lock",
];

const PACKAGE_MANAGERS: &[&str] = &["apt", "apt-get", "dpkg", "unattended-upgr", "packagekitd"];

/// Runs a guided step-by-step repair for broken packages, locks, and dependencies.
pub fn repair_system() {
    println!("\n{}", "🛠️  Guided System Repair".cyan().bold().underline());
    println!(
        "{}\n",
        "This wizard checks for stuck updates, broken dependencies, and package locks.".dimmed()
    );

    // Step 1: Check if another package manager is actively running right now
    msg_info("Step 1/4: Checking for active background updates...");
    if let Some(proc_name) = find_running_package_manager() {
        msg_warn(&format!(
            "A system update is currently running in the background ('{}').",
            proc_name
        ));
        println!(
            "{}",
            "💡 Please wait a few minutes for it to finish, then run 'repair system' again.".cyan()
        );
        return;
    }
    msg_success("No conflicting background update processes running.");

    // Check for stale lock files left behind after a crash or power loss
    let stale_locks: Vec<&&str> = APT_LOCKS
        .iter()
        .filter(|path| Path::new(path).exists())
        .collect();

    if !stale_locks.is_empty() {
        msg_warn("Found stale package lock file(s) from an interrupted update.");
        if ask_confirmation("Remove stale lock files so updates can work again?") {
            if !ensure_sudo("remove stale package lock files") {
                return;
            }
            for lock in stale_locks {
                let _ = Command::new("sudo").args(["rm", "-f", lock]).status();
            }
            msg_success("Stale lock files removed.");
        } else {
            msg_warn("Skipped lock cleanup. Subsequent steps may fail if locks remain active.");
        }
    }

    if !ensure_sudo("run system package repair") {
        return;
    }

    // Step 2: Finish interrupted package configurations
    msg_info("\nStep 2/4: Completing interrupted package configurations...");
    let dpkg_status = Command::new("sudo")
        .args(["dpkg", "--configure", "-a"])
        .status();

    match dpkg_status {
        Ok(s) if s.success() => msg_success("Package configurations verified."),
        _ => msg_warn("dpkg reported issues; proceeding to dependency repair..."),
    }

    // Step 3: Repair broken APT dependencies and refresh package lists
    msg_info("\nStep 3/4: Fixing broken dependencies...");
    let _ = Command::new("sudo").args(["apt", "update"]).status();
    let fix_status = Command::new("sudo")
        .args(["apt", "--fix-broken", "install", "-y"])
        .status();

    match fix_status {
        Ok(s) if s.success() => msg_success("System dependencies repaired."),
        _ => {
            msg_error("Automatic APT dependency repair encountered errors.");
            println!(
                "{}",
                "💡 Run 'check errors' to inspect recent system error messages.".cyan()
            );
        }
    }

    // Step 4: Check Flatpak runtime integrity if installed
    msg_info("\nStep 4/4: Checking Flatpak app runtime integrity...");
    if command_exists("flatpak") {
        let fp_status = Command::new("flatpak").args(["repair", "--user"]).status();

        if fp_status.map(|s| s.success()).unwrap_or(false) {
            msg_success("Flatpak user installation verified.");
        } else {
            msg_warn("Flatpak repair reported warnings.");
        }
    } else {
        println!("  {}", "Flatpak not installed (skipped).".dimmed());
    }

    println!(
        "\n{}\n",
        "✔ System repair finished. Try running 'update system' next."
            .green()
            .bold()
    );
}

/// Scans `/proc` directly to detect if APT, dpkg, or unattended-upgrades is currently active.
fn find_running_package_manager() -> Option<String> {
    let entries = fs::read_dir("/proc").ok()?;

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        if let Ok(comm) = fs::read_to_string(entry.path().join("comm")) {
            let trimmed = comm.trim();
            if PACKAGE_MANAGERS.iter().any(|pm| *pm == trimmed) {
                return Some(trimmed.to_string());
            }
        }
    }

    None
}
