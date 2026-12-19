use std::io::{self, IsTerminal, Write};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

static WINDOW_DOUBLED: AtomicBool = AtomicBool::new(false);

/// Spawns a GUI terminal window if `scb` was launched without an attached TTY (e.g., from a desktop icon).
pub fn ensure_terminal_window() {
    if std::io::stdout().is_terminal() {
        return;
    }

    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe_path.to_string_lossy().to_string();
    let args: Vec<String> = std::env::args().skip(1).collect();

    let terminals: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("mate-terminal", &["-x"]),
        ("tilix", &["-e"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("xterm", &["-e"]),
    ];

    for (term, flags) in terminals {
        let exists = Command::new("which")
            .arg(term)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        if exists {
            let mut cmd = Command::new(term);
            cmd.args(*flags).arg(&exe_str).args(&args);
            if cmd.spawn().is_ok() {
                std::process::exit(0);
            }
        }
    }
}

/// Doubles the terminal window size via xterm escape sequence, or restores normal size.
pub fn toggle_double_terminal_size() {
    let Ok(out) = Command::new("stty")
        .arg("size")
        .stdin(std::process::Stdio::inherit())
        .output()
    else {
        return;
    };

    let text = String::from_utf8_lossy(&out.stdout);
    let parts: Vec<u16> = text
        .split_whitespace()
        .filter_map(|s| s.parse::<u16>().ok())
        .collect();

    if parts.len() != 2 {
        return;
    }

    let (rows, cols) = (parts[0], parts[1]);
    let is_doubled = WINDOW_DOUBLED.load(Ordering::Relaxed);

    let (new_rows, new_cols) = if !is_doubled {
        WINDOW_DOUBLED.store(true, Ordering::Relaxed);
        (rows.saturating_mul(2), cols.saturating_mul(2))
    } else {
        WINDOW_DOUBLED.store(false, Ordering::Relaxed);
        ((rows / 2).max(24), (cols / 2).max(80))
    };

    // xterm / dtterm escape sequence to resize window in character cells
    print!("\x1b[8;{};{}t", new_rows, new_cols);
    let _ = io::stdout().flush();
}
