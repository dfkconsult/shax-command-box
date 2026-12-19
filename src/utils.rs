use colored::*;
use std::io::{self, Write};
use std::process::{Command, Stdio};

/// Prompts the user for confirmation with a `[y/N]` question.
/// Accepts `y`, `yes`, `j`, or `ja` (case-insensitive) as confirmation.
pub fn ask_confirmation(question: &str) -> bool {
    print!("{} [y/N]: ", question.yellow().bold());
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let trimmed = input.trim().to_lowercase();
        return trimmed == "y" || trimmed == "yes" || trimmed == "j" || trimmed == "ja";
    }
    false
}

/// Checks if a binary is available in the system `PATH`.
pub fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Ensures administrator (`sudo`) privileges are active before running privileged commands.
/// Returns `false` if authentication was cancelled or failed.
pub fn ensure_sudo(reason: &str) -> bool {
    println!(
        "{}",
        format!("🔑 Administrator privileges required ({}).", reason).cyan()
    );
    let status = Command::new("sudo").arg("-v").status();

    match status {
        Ok(s) if s.success() => true,
        _ => {
            msg_error("Authentication failed or cancelled.");
            false
        }
    }
}

/// Prints a standardized green success message.
pub fn msg_success(text: &str) {
    println!("{}", format!("✔ {}", text).green());
}

/// Prints a standardized yellow warning message.
pub fn msg_warn(text: &str) {
    println!("{}", format!("⚠ {}", text).yellow());
}

/// Prints a standardized red error message.
pub fn msg_error(text: &str) {
    println!("{}", format!("✖ {}", text).red());
}

/// Prints a standardized cyan status/progress message.
pub fn msg_info(text: &str) {
    println!("{}", text.cyan());
}
