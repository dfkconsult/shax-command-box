use crate::utils::{command_exists, msg_error, msg_info, msg_success, msg_warn};
use colored::*;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Expands a leading `~` to the user's home directory.
fn expand_tilde(path_str: &str) -> PathBuf {
    if path_str == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    }
    if let Some(stripped) = path_str.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }
    PathBuf::from(path_str)
}

/// Lists folders first, then files with human-readable sizes.
pub fn list_files(path_opt: Option<&str>) {
    let target = match path_opt {
        Some(p) => expand_tilde(p),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };

    if !target.exists() {
        msg_error(&format!("Path '{}' does not exist.", target.display()));
        return;
    }

    if target.is_file() {
        let size = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        println!(
            "📄 {} ({})",
            target.display().to_string().bold(),
            format_size(size).dimmed()
        );
        return;
    }

    let Ok(entries) = fs::read_dir(&target) else {
        msg_error(&format!(
            "Permission denied reading '{}'.",
            target.display()
        ));
        return;
    };

    let mut folders: Vec<String> = Vec::new();
    let mut files: Vec<(String, u64)> = Vec::new();

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue; // Hide dotfiles for beginners
        }

        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                folders.push(name);
            } else {
                files.push((name, meta.len()));
            }
        }
    }

    folders.sort_by_key(|a| a.to_lowercase());
    files.sort_by_key(|a| a.0.to_lowercase());

    println!(
        "\n📂 Contents of {}:",
        target.display().to_string().cyan().bold()
    );

    if folders.is_empty() && files.is_empty() {
        println!("  {}", "(Folder is empty)".dimmed());
        return;
    }

    for folder in &folders {
        println!("  📁 {}/", folder.blue().bold());
    }

    for (file, size) in &files {
        println!("  📄 {:<36} {}", file, format_size(*size).dimmed());
    }
    println!();
}

/// Case-insensitive file search inside the user's home directory (`~/`).
pub fn find_file(query: &str) {
    let Some(home) = dirs::home_dir() else {
        msg_error("Could not determine home directory.");
        return;
    };

    msg_info(&format!("🔍 Searching for '{}' in ~/ ...", query));

    let Ok(output) = Command::new("find")
        .arg(&home)
        .args(["-maxdepth", "5", "-not", "-path", "*/.*", "-iname"])
        .arg(format!("*{}*", query))
        .output()
    else {
        msg_error("Search command failed.");
        return;
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let results: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();

    if results.is_empty() {
        msg_warn(&format!("No files or folders found matching '{}'.", query));
        return;
    }

    let home_str = home.to_string_lossy().to_string();
    msg_success(&format!("Found {} match(es):", results.len()));

    for path in results.iter().take(25) {
        let display = path.replacen(&home_str, "~", 1);
        println!("  • {}", display);
    }

    if results.len() > 25 {
        println!(
            "  {}",
            format!("... and {} more results.", results.len() - 25).dimmed()
        );
    }
}

/// Extracts common archive formats into a matching subfolder.
pub fn extract_archive(file_arg: &str) {
    let path = expand_tilde(file_arg);

    if !path.exists() || !path.is_file() {
        msg_error(&format!("Archive '{}' not found.", path.display()));
        return;
    }

    let file_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let lower = file_name.to_lowercase();

    // Determine clean destination folder name
    let folder_name = strip_archive_extension(&file_name);
    let dest_dir = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(&folder_name);

    if let Err(e) = fs::create_dir_all(&dest_dir) {
        msg_error(&format!("Could not create target folder: {}", e));
        return;
    }

    msg_info(&format!(
        "📦 Extracting '{}' into '{}/'...",
        file_name, folder_name
    ));

    let status = if lower.ends_with(".zip") {
        if !command_exists("unzip") {
            msg_error("'unzip' is not installed. Run 'install app unzip' first.");
            return;
        }
        Command::new("unzip")
            .arg("-q")
            .arg(&path)
            .arg("-d")
            .arg(&dest_dir)
            .status()
    } else if lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar.xz")
        || lower.ends_with(".txz")
        || lower.ends_with(".tar.bz2")
        || lower.ends_with(".tar")
    {
        Command::new("tar")
            .arg("-xf")
            .arg(&path)
            .arg("-C")
            .arg(&dest_dir)
            .status()
    } else if lower.ends_with(".7z") {
        if !command_exists("7z") {
            msg_error("'7z' is not installed. Run 'install app p7zip-full' first.");
            return;
        }
        Command::new("7z")
            .arg("x")
            .arg(&path)
            .arg(format!("-o{}", dest_dir.display()))
            .arg("-y")
            .status()
    } else if lower.ends_with(".rar") {
        if !command_exists("unrar") {
            msg_error("'unrar' is not installed. Run 'install app unrar' first.");
            return;
        }
        Command::new("unrar")
            .arg("x")
            .arg("-o+")
            .arg(&path)
            .arg(&dest_dir)
            .status()
    } else {
        msg_error(
            "Unsupported archive format (supported: .zip, .tar.gz, .tar.xz, .tar.bz2, .7z, .rar).",
        );
        return;
    };

    match status {
        Ok(s) if s.success() => {
            msg_success(&format!("Extracted successfully to '{}/'.", folder_name));
        }
        _ => {
            msg_error("Extraction failed. The archive may be corrupted or password-protected.");
        }
    }
}

/// Displays a text file page by page in the terminal.
pub fn more_file(file_arg: &str) {
    let path = expand_tilde(file_arg);

    if !path.exists() || !path.is_file() {
        msg_error(&format!("File '{}' not found.", path.display()));
        return;
    }

    let Ok(file) = fs::File::open(&path) else {
        msg_error(&format!("Could not open '{}'.", path.display()));
        return;
    };

    let reader = BufReader::new(file);
    let page_size = 22;
    let mut line_count = 0;

    println!(
        "\n📄 Reading {}:\n",
        path.display().to_string().cyan().bold()
    );

    for line_res in reader.lines() {
        let Ok(line) = line_res else {
            msg_warn("Stopped reading: File appears to be binary rather than plain text.");
            return;
        };

        println!("{}", line);
        line_count += 1;

        if line_count >= page_size {
            print!(
                "{}",
                "-- Press Enter for next page, or 'q' + Enter to quit --".yellow()
            );
            let _ = io::stdout().flush();

            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_err() || input.trim().eq_ignore_ascii_case("q")
            {
                println!();
                return;
            }
            line_count = 0;
        }
    }
    println!("\n{}", "-- End of file --".dimmed());
}

fn strip_archive_extension(name: &str) -> String {
    let lower = name.to_lowercase();
    for ext in &[
        ".tar.gz", ".tar.xz", ".tar.bz2", ".tgz", ".txz", ".zip", ".7z", ".rar", ".tar",
    ] {
        if lower.ends_with(ext) {
            let trimmed = &name[..name.len() - ext.len()];
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    format!("{}_extracted", name)
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
