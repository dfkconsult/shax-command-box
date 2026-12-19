use crate::utils::{
    ask_confirmation, command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn,
};
use colored::*;
use reedline::ExternalPrinter;
use serde_json::Value;
use std::collections::HashSet;
use std::process::Command;
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct BlockDevice {
    pub index: usize,
    pub name: String,       // e.g., "sdb1"
    pub path: String,       // e.g., "/dev/sdb1"
    pub label: String,      // e.g., "USB_STICK" or ""
    pub fstype: String,     // e.g., "ext4", "ntfs", "vfat", "exfat"
    pub size: String,       // e.g., "29.8G"
    pub mountpoint: String, // e.g., "/media/user/USB_STICK" or ""
    pub rm: bool,           // removable device
    pub tran: String,       // e.g., "usb", "nvme", "sata"
}

impl BlockDevice {
    pub fn display_name(&self) -> String {
        if self.label.is_empty() {
            self.name.clone()
        } else {
            format!("{} ({})", self.label, self.name)
        }
    }

    pub fn is_system_partition(&self) -> bool {
        matches!(
            self.mountpoint.as_str(),
            "/" | "/boot" | "/boot/efi" | "/home" | "/var" | "/usr" | "[SWAP]"
        )
    }
}

/// Queries `lsblk` in JSON format and returns a consistently numbered list of user-relevant partitions.
pub fn get_block_devices() -> Vec<BlockDevice> {
    let Ok(output) = Command::new("lsblk")
        .args([
            "-J",
            "-o",
            "NAME,PATH,LABEL,FSTYPE,SIZE,MOUNTPOINT,RM,TRAN,TYPE",
        ])
        .output()
    else {
        return Vec::new();
    };

    let Ok(json) = serde_json::from_slice::<Value>(&output.stdout) else {
        return Vec::new();
    };

    let mut devices = Vec::new();
    if let Some(blockdevices) = json.get("blockdevices").and_then(|v| v.as_array()) {
        for dev in blockdevices {
            collect_partitions(dev, "", false, &mut devices);
        }
    }

    for (i, dev) in devices.iter_mut().enumerate() {
        dev.index = i + 1;
    }

    devices
}

fn collect_partitions(
    node: &Value,
    parent_tran: &str,
    parent_rm: bool,
    out: &mut Vec<BlockDevice>,
) {
    let name = node["name"].as_str().unwrap_or("").to_string();
    let dev_type = node["type"].as_str().unwrap_or("");
    let tran = node["tran"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| parent_tran.to_string());
    let rm = node["rm"].as_bool().unwrap_or(parent_rm);

    // Skip loop, ram, zram, and optical devices without media
    if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("zram") {
        return;
    }

    let children = node.get("children").and_then(|v| v.as_array());
    let fstype = node["fstype"].as_str().unwrap_or("").to_string();

    // Include partitions, or whole disks that have a filesystem directly without partitions
    if dev_type == "part" || (dev_type == "disk" && children.is_none() && !fstype.is_empty()) {
        if fstype == "swap" || fstype == "squashfs" {
            return;
        }

        let path = node["path"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("/dev/{}", name));
        let label = node["label"].as_str().unwrap_or("").to_string();
        let size = node["size"].as_str().unwrap_or("?").to_string();
        let mountpoint = node["mountpoint"].as_str().unwrap_or("").to_string();

        out.push(BlockDevice {
            index: 0,
            name,
            path,
            label,
            fstype,
            size,
            mountpoint,
            rm,
            tran: tran.clone(),
        });
    }

    if let Some(kids) = children {
        for child in kids {
            collect_partitions(child, &tran, rm, out);
        }
    }
}

/// Resolves a user query (number like `"2"`, device name like `"sdb1"`, or label) to a `BlockDevice`.
pub fn find_device(query: &str) -> Option<BlockDevice> {
    let q = query.trim().trim_start_matches("/dev/");
    let devices = get_block_devices();

    // 1. Match by 1-based index
    if let Ok(idx) = q.parse::<usize>() {
        if let Some(dev) = devices.iter().find(|d| d.index == idx) {
            return Some(dev.clone());
        }
    }

    // 2. Exact match on device name (e.g., "sdb1") or label
    if let Some(dev) = devices.iter().find(|d| {
        d.name.eq_ignore_ascii_case(q) || (!d.label.is_empty() && d.label.eq_ignore_ascii_case(q))
    }) {
        return Some(dev.clone());
    }

    // 3. Partial match on label
    devices
        .into_iter()
        .find(|d| !d.label.is_empty() && d.label.to_lowercase().contains(&q.to_lowercase()))
}

/// Helper used by `extra.rs` (`allow app <app> drive <nr>`) to look up a mounted drive's path.
pub fn resolve_drive_mountpoint(query: &str) -> Option<(String, String)> {
    let dev = find_device(query)?;
    if dev.mountpoint.is_empty() {
        None
    } else {
        Some((dev.display_name(), dev.mountpoint))
    }
}

/// Returns completion candidates (numbers, device names, labels) for the dynamic tab completer.
pub fn get_drive_completion_names() -> Vec<String> {
    let mut names = Vec::new();
    for dev in get_block_devices() {
        names.push(dev.index.to_string());
        names.push(dev.name);
        if !dev.label.is_empty() && !dev.label.contains(' ') {
            names.push(dev.label);
        }
    }
    names
}

/// Lists all detected drives and partitions in a beginner-friendly overview.
pub fn check_drives() {
    let devices = get_block_devices();
    if devices.is_empty() {
        msg_warn("No drives or partitions were detected.");
        return;
    }

    println!("\n{}", "Connected Drives & Partitions:".bold().underline());
    for dev in &devices {
        let status = if dev.mountpoint.is_empty() {
            "Not mounted".yellow().to_string()
        } else {
            format!("Mounted at {}", dev.mountpoint).green().to_string()
        };

        let tag = if dev.is_system_partition() {
            " [System]".dimmed().to_string()
        } else if dev.rm || dev.tran == "usb" {
            " [USB/Removable]".cyan().to_string()
        } else {
            String::new()
        };

        let fs_info = if dev.fstype.is_empty() {
            "unknown fs".to_string()
        } else {
            dev.fstype.clone()
        };

        println!(
            "  {}. {:<24} {:>7}  ({:<6})  {}{}",
            dev.index.to_string().cyan().bold(),
            dev.display_name().bold(),
            dev.size,
            fs_info,
            status,
            tag
        );
    }
    println!(
        "\n{}",
        "💡 Use 'mount drive <nr>', 'unmount drive <nr>', or 'check drive <nr>'.".dimmed()
    );
}

/// Displays detailed information and free space for a single drive.
pub fn check_drive(query: &str) {
    let Some(dev) = find_device(query) else {
        msg_error(&format!(
            "Drive '{}' not found. Run 'check drives' first.",
            query
        ));
        return;
    };

    println!(
        "\n{}",
        format!("Drive Details: {}", dev.display_name())
            .cyan()
            .bold()
            .underline()
    );
    println!("  Device path:   {}", dev.path);
    println!(
        "  Filesystem:    {}",
        if dev.fstype.is_empty() {
            "Unknown"
        } else {
            &dev.fstype
        }
    );
    println!("  Total size:    {}", dev.size);
    println!(
        "  Connection:    {}",
        if dev.tran.is_empty() {
            "Internal"
        } else {
            &dev.tran
        }
    );

    if dev.mountpoint.is_empty() {
        println!("  Status:        {}", "Not mounted".yellow());
        println!(
            "\n{}",
            format!(
                "💡 Run 'mount drive {}' to access files on this drive.",
                dev.index
            )
            .cyan()
        );
    } else {
        println!("  Mounted at:    {}", dev.mountpoint.green());
        if let Ok(out) = Command::new("df").args(["-h", &dev.mountpoint]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().nth(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 5 {
                    println!(
                        "  Space usage:   {} used of {} ({} free, {} full)",
                        cols[2],
                        cols[1],
                        cols[3].green(),
                        cols[4]
                    );
                }
            }
        }
    }
    println!();
}

/// Mounts a drive via udisks2/Polkit (no password needed if permitted by desktop session)
/// and creates a readable shortcut in ~/Drives/<name> if the drive has no label.
pub fn mount_drive(query: &str) {
    let Some(dev) = find_device(query) else {
        msg_error(&format!(
            "Drive '{}' not found. Run 'check drives' first.",
            query
        ));
        return;
    };

    if !dev.mountpoint.is_empty() {
        msg_success(&format!(
            "'{}' is already mounted at {}.",
            dev.display_name(),
            dev.mountpoint
        ));
        return;
    }

    msg_info(&format!("🔌 Mounting '{}'...", dev.display_name()));

    // Always use udisksctl (same D-Bus/Polkit trust model as GUI file managers)
    let output = Command::new("udisksctl")
        .args(["mount", "-b", &dev.path])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            // Extract actual mountpoint from "Mounted /dev/sda1 at /media/user/..."
            let actual_mount = stdout
                .split(" at ")
                .nth(1)
                .map(|s| s.trim_end_matches('.').trim().to_string())
                .unwrap_or_default();

            if dev.label.is_empty() && !actual_mount.is_empty() {
                if let Some(home) = dirs::home_dir() {
                    let drives_dir = home.join("Drives");
                    let _ = std::fs::create_dir_all(&drives_dir);
                    let link_path = drives_dir.join(&dev.name);
                    let _ = std::fs::remove_file(&link_path);
                    if std::os::unix::fs::symlink(&actual_mount, &link_path).is_ok() {
                        msg_success(&format!(
                            "Mounted '{}' -> accessible at {}",
                            dev.name,
                            link_path.display()
                        ));
                        return;
                    }
                }
            }

            msg_success(&stdout);
        }
        Ok(out) => {
            handle_mount_error(&String::from_utf8_lossy(&out.stderr), dev.index);
        }
        Err(_) => {
            msg_error("'udisksctl' is not available on this system.");
        }
    }
}

fn handle_mount_error(err: &str, dev_index: usize) {
    if err.to_lowercase().contains("hibernated")
        || err.to_lowercase().contains("unsafe state")
        || err.to_lowercase().contains("dirty")
    {
        msg_error("Drive is locked by Windows Fast Startup / Hibernation.");
        println!(
            "{}",
            format!(
                "💡 Run 'unlock drive {}' to safely clear the Windows lock.",
                dev_index
            )
            .cyan()
        );
    } else {
        msg_error(&format!("Could not mount drive: {}", err.trim()));
    }
}

/// Safely unmounts a drive and checks for blocking applications if busy.
pub fn unmount_drive(query: &str) {
    let Some(dev) = find_device(query) else {
        msg_error(&format!(
            "Drive '{}' not found. Run 'check drives' first.",
            query
        ));
        return;
    };

    if dev.is_system_partition() {
        msg_error("Cannot unmount an active system partition.");
        return;
    }

    if dev.mountpoint.is_empty() {
        msg_warn(&format!("'{}' is already unmounted.", dev.display_name()));
        return;
    }

    msg_info(&format!("⏏️  Unmounting '{}'...", dev.display_name()));

    // Try udisksctl first (works without sudo for user-mounted drives)
    let udisks_ok = Command::new("udisksctl")
        .args(["unmount", "-b", &dev.path, "--no-user-interaction"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if udisks_ok {
        msg_success(&format!(
            "'{}' has been safely unmounted. You can unplug it now.",
            dev.display_name()
        ));
        return;
    }

    // Fallback to `sudo umount` for drives mounted at /media/$USER/<dev.name>
    if !ensure_sudo(&format!("unmount '{}'", dev.display_name())) {
        return;
    }

    let status = Command::new("sudo")
        .args(["umount", &dev.mountpoint])
        .status();

    if status.map(|s| s.success()).unwrap_or(false) {
        // Remove empty custom mount directory if present
        let _ = Command::new("sudo")
            .args(["rmdir", &dev.mountpoint])
            .status();
        msg_success(&format!(
            "'{}' has been safely unmounted. You can unplug it now.",
            dev.display_name()
        ));
    } else {
        msg_error(&format!("Could not unmount '{}'.", dev.display_name()));
        show_mountpoint_blockers(&dev.mountpoint);
    }
}

fn show_mountpoint_blockers(mountpoint: &str) {
    if command_exists("fuser") {
        if let Ok(out) = Command::new("fuser").args(["-vm", mountpoint]).output() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            if !stderr.trim().is_empty() {
                println!(
                    "{}",
                    "⚠ The following programs are still using this drive:".yellow()
                );
                for line in stderr.lines().skip(1) {
                    println!("  {}", line.trim());
                }
                println!(
                    "{}",
                    "💡 Close any open files or file manager windows on this drive and try again."
                        .cyan()
                );
            }
        }
    }
}
/// Repairs write permissions on a drive (uses remount with uid/gid for Windows filesystems, chown for Linux filesystems).
pub fn fix_drive(query: &str) {
    let Some(dev) = find_device(query) else {
        msg_error(&format!(
            "Drive '{}' not found. Run 'check drives' first.",
            query
        ));
        return;
    };
    if dev.is_system_partition() {
        msg_error("Refusing to modify permissions on a system partition.");
        return;
    }
    if dev.mountpoint.is_empty() {
        msg_warn(&format!(
            "'{}' is not mounted. Mount it first with 'mount drive {}'.",
            dev.display_name(),
            dev.index
        ));
        return;
    }
    let fs = dev.fstype.to_lowercase();
    let uid = unsafe { libc::geteuid() };
    let gid = unsafe { libc::getegid() };
    if !ensure_sudo(&format!(
        "repair write permissions on '{}'",
        dev.display_name()
    )) {
        return;
    }
    // Windows filesystems (vfat, exfat, ntfs) do not support Linux chown; they require remounting with uid/gid
    if fs == "vfat" || fs == "exfat" || fs == "ntfs" || fs == "ntfs3" || fs == "fuseblk" {
        msg_info(&format!(
            "🔧 Remounting '{}' ({}) with full user write access...",
            dev.display_name(),
            fs
        ));
        let opts = format!("remount,rw,uid={},gid={}", uid, gid);
        let status = Command::new("sudo")
            .args(["mount", "-o", &opts, &dev.mountpoint])
            .status();
        if status.map(|s| s.success()).unwrap_or(false) {
            msg_success(&format!(
                "Write access restored on '{}'.",
                dev.display_name()
            ));
        } else {
            msg_error("Remount failed. If this is an NTFS drive locked by Windows, run 'unlock drive ' first.");
        }
    } else {
        msg_info(&format!(
            "🔧 Updating ownership on '{}' ({})...",
            dev.display_name(),
            fs
        ));
        let owner = format!("{}:{}", uid, gid);
        let status = Command::new("sudo")
            .args(["chown", "-R", &owner, &dev.mountpoint])
            .status();
        if status.map(|s| s.success()).unwrap_or(false) {
            msg_success(&format!(
                "Write permissions repaired on '{}'.",
                dev.display_name()
            ));
        } else {
            msg_error(&format!(
                "Failed to update permissions on '{}'.",
                dev.display_name()
            ));
        }
    }
}
/// Clears the Windows hibernation / Fast Startup dirty flag on an NTFS partition and mounts it read-write.
pub fn unlock_drive(query: &str) {
    let Some(dev) = find_device(query) else {
        msg_error(&format!(
            "Drive '{}' not found. Run 'check drives' first.",
            query
        ));
        return;
    };
    if dev.is_system_partition() {
        msg_error("Cannot run unlock on an active system partition.");
        return;
    }
    let fs = dev.fstype.to_lowercase();
    if !fs.contains("ntfs") && fs != "fuseblk" {
        msg_warn(&format!(
            "'{}' uses filesystem '{}'. Windows Fast Startup locks only affect NTFS drives.",
            dev.display_name(),
            dev.fstype
        ));
        return;
    }
    if !command_exists("ntfsfix") {
        msg_error("'ntfsfix' is not installed. Run 'install app ntfs-3g' first.");
        return;
    }
    println!(
                    "{}",
                    "⚠ Note: If Windows is currently hibernated (not fully shut down), clearing the lock may discard unsaved Windows session state."
                    .yellow()
                    );
    if !ask_confirmation(&format!("Unlock NTFS drive '{}' now?", dev.display_name())) {
        msg_warn("Unlock cancelled.");
        return;
    }
    if !ensure_sudo(&format!("unlock NTFS drive '{}'", dev.display_name())) {
        return;
    }
    // Unmount first if mounted read-only
    if !dev.mountpoint.is_empty() {
        let _ = Command::new("udisksctl")
            .args(["unmount", "-b", &dev.path, "--no-user-interaction"])
            .status();
    }
    msg_info(&format!(
        "🔓 Repairing NTFS state on '{}'...",
        dev.display_name()
    ));
    let status = Command::new("sudo")
        .args(["ntfsfix", "-d", &dev.path])
        .status();
    if status.map(|s| s.success()).unwrap_or(false) {
        msg_success("Windows lock cleared! Mounting drive now...");
        mount_drive(&dev.index.to_string());
    } else {
        msg_error("ntfsfix failed. The drive may have hardware errors or require Windows chkdsk.");
    }
}
/// Background thread that detects newly plugged-in USB drives and notifies the user cleanly.
pub fn start_usb_automount_watcher(printer: ExternalPrinter<String>) {
    thread::spawn(move || {
        let mut known_usb: HashSet<String> = get_block_devices()
            .into_iter()
            .filter(|d| d.rm || d.tran == "usb")
            .map(|d| d.path)
            .collect();
        loop {
            thread::sleep(Duration::from_secs(3));
            let current_usb: Vec<BlockDevice> = get_block_devices()
                .into_iter()
                .filter(|d| d.rm || d.tran == "usb")
                .collect();
            for dev in &current_usb {
                if !known_usb.contains(&dev.path) {
                    let msg = if dev.mountpoint.is_empty() {
                        format!(
                    "🔌 New USB drive detected: {} (Drive {}) — type 'mount drive {}' to open it.",
                    dev.display_name(),
                    dev.index,
                    dev.index
                    )
                    } else {
                        format!(
                            "🔌 New USB drive connected & mounted: {} at {}",
                            dev.display_name(),
                            dev.mountpoint
                        )
                    };
                    let _ = printer.print(msg);
                }
            }
            known_usb = current_usb.into_iter().map(|d| d.path).collect();
        }
    });
}
