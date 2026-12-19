use crate::utils::{command_exists, msg_info, msg_success, msg_warn};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

/// Restarts the user's audio server (PipeWire or PulseAudio) and Bluetooth service.
pub fn reset_audio() {
    msg_info("🔊 Restarting sound and audio services...");

    let mut restarted_any = false;

    // 1. PipeWire (modern Ubuntu, Fedora, Mint 22+, Arch)
    if command_exists("pipewire") {
        let _ = Command::new("systemctl")
            .args([
                "--user",
                "restart",
                "pipewire.service",
                "pipewire-pulse.service",
                "wireplumber.service",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        restarted_any = true;
    }

    // 2. PulseAudio (classic Ubuntu / Linux Mint)
    if command_exists("pulseaudio") {
        let _ = Command::new("pulseaudio")
            .arg("-k")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        thread::sleep(Duration::from_millis(600));

        let _ = Command::new("pulseaudio")
            .arg("--start")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        restarted_any = true;
    }

    // 3. Reload Bluetooth audio module if bluetoothctl is available
    if command_exists("bluetoothctl") {
        let _ = Command::new("bluetoothctl")
            .args(["power", "off"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        thread::sleep(Duration::from_millis(500));

        let _ = Command::new("bluetoothctl")
            .args(["power", "on"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    if restarted_any {
        msg_success("Audio services restarted. Please test your sound output now.");
    } else {
        msg_warn("No supported audio service (PipeWire or PulseAudio) was detected.");
    }
}
