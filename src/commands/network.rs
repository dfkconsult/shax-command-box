use crate::utils::{command_exists, ensure_sudo, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::process::{Command, Stdio};

/// Displays the active Wi-Fi network name (SSID), signal strength, and saved password.
pub fn show_wifi() {
    if !command_exists("nmcli") {
        msg_error("'nmcli' (NetworkManager) is not available on this system.");
        return;
    }

    msg_info("📶 Checking active Wi-Fi connection...");

    // Find active Wi-Fi connection name
    let Ok(active_out) = Command::new("nmcli")
        .args([
            "-t",
            "-f",
            "TYPE,NAME,DEVICE",
            "connection",
            "show",
            "--active",
        ])
        .output()
    else {
        msg_error("Failed to query NetworkManager.");
        return;
    };

    let stdout = String::from_utf8_lossy(&active_out.stdout);
    let wifi_line = stdout.lines().find(|l| l.starts_with("802-11-wireless:"));

    let Some(line) = wifi_line else {
        msg_warn("You are not currently connected to a Wi-Fi network.");
        return;
    };

    let parts: Vec<&str> = line.split(':').collect();
    let conn_name = parts.get(1).copied().unwrap_or("Unknown");
    let device = parts.get(2).copied().unwrap_or("");

    println!("\n{}", "Active Wi-Fi Connection:".bold().underline());
    println!("  Network (SSID): {}", conn_name.green().bold());
    if !device.is_empty() {
        println!("  Adapter:        {}", device);
    }

    // Retrieve saved Wi-Fi password via nmcli
    if let Ok(pw_out) = Command::new("nmcli")
        .args([
            "-s",
            "-g",
            "802-11-wireless-security.psk",
            "connection",
            "show",
            conn_name,
        ])
        .output()
    {
        let psk = String::from_utf8_lossy(&pw_out.stdout).trim().to_string();
        if !psk.is_empty() {
            println!("  Password:       {}", psk.yellow().bold());
        } else {
            println!(
                "  Password:       {}",
                "(Open network or password requires admin privileges)".dimmed()
            );
        }
    }
    println!();
}

/// Displays the local IPv4 address(es) and the public IPv4 address.
pub fn show_ip() {
    println!("\n{}", "🌐 IP Addresses (IPv4)".cyan().bold().underline());

    // 1. Local IPv4 addresses (excluding loopback 127.0.0.1)
    let mut local_ips: Vec<(String, String)> = Vec::new();
    if let Ok(out) = Command::new("ip")
        .args(["-4", "-o", "addr", "show"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let iface = parts[1];
                let ip = parts[3].split('/').next().unwrap_or("");
                if iface == "lo" || ip.starts_with("127.") || ip.is_empty() {
                    continue;
                }
                local_ips.push((iface.to_string(), ip.to_string()));
            }
        }
    }

    if local_ips.is_empty() {
        msg_warn("No local IPv4 address found (check your network connection).");
    } else {
        for (iface, ip) in local_ips {
            println!("  Local IP ({}):  {}", iface, ip.green().bold());
        }
    }

    // 2. Public IPv4 address
    msg_info("🔍 Checking public IPv4 address...");
    let public_ip = fetch_public_ipv4();
    match public_ip {
        Some(ip) => println!("  Public IP:        {}", ip.cyan().bold()),
        None => msg_error("Could not determine public IPv4 address (offline or blocked)."),
    }
    println!();
}

fn fetch_public_ipv4() -> Option<String> {
    if !command_exists("curl") {
        return None;
    }

    const ENDPOINTS: &[&str] = &[
        "https://ipify.org",
        "https://icanhazip.com",
        "https://ifconfig.me",
    ];

    for url in ENDPOINTS {
        if let Ok(out) = Command::new("curl")
            .args(["-4", "-fsSL", "--max-time", "4", url])
            .output()
        {
            if out.status.success() {
                let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if is_valid_ipv4(&ip) {
                    return Some(ip);
                }
            }
        }
    }
    None
}

fn is_valid_ipv4(ip: &str) -> bool {
    let parts: Vec<&str> = ip.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok())
}

/// Restarts NetworkManager and toggles Wi-Fi radio to resolve connection drops.
pub fn reset_network() {
    if !ensure_sudo("restart network services") {
        return;
    }

    msg_info("🌐 Restarting NetworkManager...");

    if command_exists("nmcli") {
        let _ = Command::new("nmcli")
            .args(["radio", "wifi", "off"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        std::thread::sleep(std::time::Duration::from_millis(800));

        let _ = Command::new("nmcli")
            .args(["radio", "wifi", "on"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    let status = Command::new("sudo")
        .args(["systemctl", "restart", "NetworkManager"])
        .status();

    if status.map(|s| s.success()).unwrap_or(false) {
        msg_success("Network services restarted. Reconnecting shortly...");
    } else {
        msg_error("Failed to restart NetworkManager.");
    }
}

/// Flushes the local system DNS cache.
pub fn reset_dns() {
    if !ensure_sudo("flush the system DNS cache") {
        return;
    }

    msg_info("🧹 Flushing DNS cache...");

    let flushed = if command_exists("resolvectl") {
        Command::new("sudo")
            .args(["resolvectl", "flush-caches"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else if command_exists("systemd-resolve") {
        Command::new("sudo")
            .args(["systemd-resolve", "--flush-caches"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else {
        false
    };

    if flushed {
        msg_success("DNS cache flushed successfully.");
    } else {
        msg_warn("No systemd DNS cache service was found to flush.");
    }
}
