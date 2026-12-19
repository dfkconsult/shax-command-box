use crate::{commands, help};
use clap::{error::ErrorKind, Parser, Subcommand};
use colored::*;
use reedline::{Prompt, PromptEditMode, PromptHistorySearch, PromptHistorySearchStatus};
use std::borrow::Cow;

pub struct ScbPrompt;

impl Prompt for ScbPrompt {
    fn render_prompt_left(&self) -> Cow<'_, str> {
        let cwd = std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let home = dirs::home_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let short_cwd = if !home.is_empty() && cwd.starts_with(&home) {
            cwd.replacen(&home, "~", 1)
        } else {
            cwd
        };

        Cow::Owned(format!(
            "{} {}",
            short_cwd.cyan().bold(),
            "scb>".green().bold()
        ))
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_indicator(&self, _edit_mode: PromptEditMode) -> Cow<'_, str> {
        Cow::Borrowed(" ")
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        Cow::Borrowed("::: ")
    }

    fn render_prompt_history_search_indicator(
        &self,
        history_search: PromptHistorySearch,
    ) -> Cow<'_, str> {
        let prefix = match history_search.status {
            PromptHistorySearchStatus::Passing => "",
            PromptHistorySearchStatus::Failing => "failing ",
        };
        Cow::Owned(format!(
            "({}reverse-search: {}) ",
            prefix, history_search.term
        ))
    }
}

#[derive(Parser)]
#[command(
    name = "scb",
    no_binary_name = true,
    disable_help_flag = true,
    disable_help_subcommand = true
)]
pub struct ScbCli {
    #[command(subcommand)]
    pub command: ScbCommand,
}

#[derive(Subcommand)]
pub enum ScbCommand {
    /// Install software or drivers
    Install {
        #[command(subcommand)]
        target: InstallNoun,
    },
    /// Remove software
    Remove {
        #[command(subcommand)]
        target: RemoveNoun,
    },
    /// Update the system
    Update {
        #[command(subcommand)]
        target: UpdateNoun,
    },
    /// Repair system issues or drives
    Repair {
        #[command(subcommand)]
        target: RepairNoun,
    },
    /// Clean up temporary files, caches, and logs
    Clean {
        #[command(subcommand)]
        target: CleanNoun,
    },
    /// Reset audio, network, or DNS
    Reset {
        #[command(subcommand)]
        target: ResetNoun,
    },
    /// Fix dual-boot time or drive permissions
    Fix {
        #[command(subcommand)]
        target: FixNoun,
    },
    /// Show Wi-Fi, IP address, or rarely used apps
    Show {
        #[command(subcommand)]
        target: ShowNoun,
    },
    /// Check disk, drives, hardware, battery, or errors
    Check {
        #[command(subcommand)]
        target: CheckNoun,
    },
    /// Mount a drive
    Mount {
        #[command(subcommand)]
        target: MountNoun,
    },
    /// Unmount a drive
    Unmount {
        #[command(subcommand)]
        target: UnmountNoun,
    },
    /// Unlock a Windows-locked NTFS drive
    Unlock {
        #[command(subcommand)]
        target: UnlockNoun,
    },
    /// Search for files
    Find {
        #[command(subcommand)]
        target: FindNoun,
    },
    /// List folder contents
    List {
        /// Optional folder path (supports names with spaces)
        #[arg(num_args = 0..)]
        path: Vec<String>,
    },
    /// Extract an archive
    Extract {
        /// Archive filename (supports names with spaces)
        #[arg(num_args = 1..)]
        file: Vec<String>,
    },
    /// Display a text file page by page
    More {
        /// Text filename (supports names with spaces)
        #[arg(num_args = 1..)]
        file: Vec<String>,
    },
    /// Grant Flatpak permissions
    Allow {
        #[command(subcommand)]
        target: AllowNoun,
    },
    /// Show and close top RAM-consuming apps
    Memwaste,
    /// Show help overview
    Help,
    /// Exit the shell
    Exit,
}

#[derive(Subcommand)]
pub enum InstallNoun {
    /// Install an application or local .deb package
    App {
        /// Package name or path to .deb file
        #[arg(num_args = 1..)]
        name: Vec<String>,
    },
    /// Install recommended hardware drivers
    Drivers,
}

#[derive(Subcommand)]
pub enum RemoveNoun {
    /// Completely remove an application
    App {
        /// Name of the application
        #[arg(num_args = 1..)]
        name: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum UpdateNoun {
    /// Update system and all installed apps
    System,
}

#[derive(Subcommand)]
pub enum RepairNoun {
    /// Guided system repair
    System,
}

#[derive(Subcommand)]
pub enum CleanNoun {
    /// Clean caches, logs, and trash
    System,
}

#[derive(Subcommand)]
pub enum ResetNoun {
    /// Restart sound and Bluetooth audio
    Audio,
    /// Restart Wi-Fi and network manager
    Network,
    /// Flush DNS cache
    Dns,
}

#[derive(Subcommand)]
pub enum FixNoun {
    /// Fix dual-boot clock offset (Windows/Linux)
    Time,
    /// Repair write permissions on a drive
    Drive {
        /// Drive name or number (e.g. '1', 'sdb1')
        name: String,
    },
}

#[derive(Subcommand)]
pub enum ShowNoun {
    /// Show current Wi-Fi network and password
    Wifi,
    /// Show local and public IP addresses
    Ip,
    /// Show rarely used applications
    Appwaste,
}

#[derive(Subcommand)]
pub enum CheckNoun {
    /// Check disk space and largest folders
    Disk,
    /// List all connected drives
    Drives,
    /// Inspect a single drive in detail
    Drive {
        /// Drive name or number
        name: String,
    },
    /// Check CPU, GPU, RAM, and temperatures
    Hardware,
    /// Show system errors since boot
    Errors,
    /// Find frozen or blocking apps
    Blocked,
    /// Check battery status and health
    Battery,
}

#[derive(Subcommand)]
pub enum MountNoun {
    /// Mount a drive
    Drive {
        /// Drive name or number
        name: String,
    },
}

#[derive(Subcommand)]
pub enum UnmountNoun {
    /// Safely unmount a drive
    Drive {
        /// Drive name or number
        name: String,
    },
}

#[derive(Subcommand)]
pub enum UnlockNoun {
    /// Remove Windows Fast Startup / Hibernation lock
    Drive {
        /// Drive name or number
        name: String,
    },
}

#[derive(Subcommand)]
pub enum FindNoun {
    /// Search for a file in your home directory (~/)
    File {
        /// Search term or filename
        #[arg(num_args = 1..)]
        name: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum AllowNoun {
    /// Grant a Flatpak app access to a specific drive
    App {
        /// Name of the Flatpak app
        app: String,
        /// Literal keyword 'drive'
        #[arg(value_parser = ["drive"])]
        keyword: String,
        /// Drive number or name
        drive: String,
    },
}

/// Splits user input into arguments while respecting single and double quotes.
fn tokenize_input(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote_char: Option<char> = None;

    for ch in input.chars() {
        match quote_char {
            Some(q) if ch == q => {
                quote_char = None;
            }
            Some(_) => {
                current.push(ch);
            }
            None if ch == '"' || ch == '\'' => {
                quote_char = Some(ch);
            }
            None if ch.is_whitespace() => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            None => {
                current.push(ch);
            }
        }
    }

    if !current.is_empty() {
        args.push(current);
    }

    args
}

/// Parses and executes a command line. Returns `false` when `exit` is requested.
pub fn parse_and_execute(input: &str) -> bool {
    let args = tokenize_input(input);
    if args.is_empty() {
        return true;
    }

    match ScbCli::try_parse_from(&args) {
        Ok(cli) => match cli.command {
            ScbCommand::Install { target } => match target {
                InstallNoun::App { name } => commands::install::install_app(&name.join(" ")),
                InstallNoun::Drivers => commands::hardware::install_drivers(),
            },
            ScbCommand::Remove { target } => match target {
                RemoveNoun::App { name } => commands::remove::remove_app(&name.join(" ")),
            },
            ScbCommand::Update { target } => match target {
                UpdateNoun::System => commands::maintenance::update_system(),
            },
            ScbCommand::Repair { target } => match target {
                RepairNoun::System => commands::repair::repair_system(),
            },
            ScbCommand::Clean { target } => match target {
                CleanNoun::System => commands::maintenance::clean_system(),
            },
            ScbCommand::Reset { target } => match target {
                ResetNoun::Audio => commands::audio::reset_audio(),
                ResetNoun::Network => commands::network::reset_network(),
                ResetNoun::Dns => commands::network::reset_dns(),
            },
            ScbCommand::Fix { target } => match target {
                FixNoun::Time => commands::maintenance::fix_time(),
                FixNoun::Drive { name } => commands::drive::fix_drive(&name),
            },
            ScbCommand::Show { target } => match target {
                ShowNoun::Wifi => commands::network::show_wifi(),
                ShowNoun::Ip => commands::network::show_ip(),
                ShowNoun::Appwaste => commands::maintenance::show_least_used_apps(),
            },
            ScbCommand::Check { target } => match target {
                CheckNoun::Disk => commands::diagnostics::check_disk(),
                CheckNoun::Drives => commands::drive::check_drives(),
                CheckNoun::Drive { name } => commands::drive::check_drive(&name),
                CheckNoun::Hardware => commands::hardware::check_hardware(),
                CheckNoun::Errors => commands::diagnostics::check_errors(),
                CheckNoun::Blocked => commands::diagnostics::check_blocked(),
                CheckNoun::Battery => commands::hardware::check_battery(),
            },
            ScbCommand::Mount { target } => match target {
                MountNoun::Drive { name } => commands::drive::mount_drive(&name),
            },
            ScbCommand::Unmount { target } => match target {
                UnmountNoun::Drive { name } => commands::drive::unmount_drive(&name),
            },
            ScbCommand::Unlock { target } => match target {
                UnlockNoun::Drive { name } => commands::drive::unlock_drive(&name),
            },
            ScbCommand::Find { target } => match target {
                FindNoun::File { name } => commands::files::find_file(&name.join(" ")),
            },
            ScbCommand::List { path } => {
                let target_path = if path.is_empty() {
                    None
                } else {
                    Some(path.join(" "))
                };
                commands::files::list_files(target_path.as_deref());
            }
            ScbCommand::Extract { file } => commands::files::extract_archive(&file.join(" ")),
            ScbCommand::More { file } => commands::files::more_file(&file.join(" ")),
            ScbCommand::Allow { target } => match target {
                AllowNoun::App {
                    app,
                    keyword: _,
                    drive,
                } => commands::extra::allow_app_drive(&app, &drive),
            },
            ScbCommand::Memwaste => commands::memwaste::check_memwaste(),
            ScbCommand::Help => help::print_help(),
            ScbCommand::Exit => return false,
        },
        Err(e) => handle_parse_error(&args, e),
    }
    true
}

fn handle_parse_error(args: &[String], err: clap::Error) {
    let verb = args[0].to_lowercase();
    if verb == "cd" {
        handle_cd(args);
        return;
    }

    match err.kind() {
        ErrorKind::InvalidSubcommand => {
            if args.len() == 1 {
                println!(
                    "{}",
                    format!(
                        "⚠ Unknown command '{}'. Type 'help' to see all available commands.",
                        args[0]
                    )
                    .yellow()
                );
            } else {
                println!(
                    "{}",
                    format!("⚠ '{}' cannot be combined with '{}'.", args[0], args[1]).yellow()
                );
                print_verb_hint(&verb);
            }
        }
        ErrorKind::MissingRequiredArgument => {
            println!(
                "{}",
                "⚠ Missing information (e.g., an app name, filename, or drive).".yellow()
            );
            print_verb_hint(&verb);
        }
        _ => {
            println!(
                "{}",
                "⚠ Command not recognized. Type 'help' for an overview.".yellow()
            );
            print_verb_hint(&verb);
        }
    }
}

/// Checks whether a canonicalized path is safe for beginners to navigate into:
/// allowed inside the user's home directory (`~/`) or on mounted external/data drives (`/media`, `/mnt`, `/run/media`).
pub fn is_allowed_user_path(resolved: &std::path::Path, home: &std::path::Path) -> bool {
    if resolved.starts_with(home) {
        return true;
    }

    // Allow mounted data partitions, external USB/DVD drives, and network shares
    const ALLOWED_MOUNT_ROOTS: &[&str] = &["/media", "/mnt", "/run/media"];
    ALLOWED_MOUNT_ROOTS
        .iter()
        .any(|root| resolved.starts_with(root))
}

/// Safely changes the working directory while restricting navigation on the system partition to `~/`.
fn handle_cd(args: &[String]) {
    let Some(home) = dirs::home_dir() else {
        println!("{}", "✖ Could not determine home directory.".red());
        return;
    };

    let target_path = if args.len() > 1 {
        let raw = args[1..].join(" ");
        if raw == "~" {
            home.clone()
        } else if let Some(stripped) = raw.strip_prefix("~/") {
            home.join(stripped)
        } else {
            std::path::PathBuf::from(raw)
        }
    } else {
        home.clone()
    };

    match std::fs::canonicalize(&target_path) {
        Ok(resolved) => {
            if is_allowed_user_path(&resolved, &home) {
                if let Err(e) = std::env::set_current_dir(&resolved) {
                    println!(
                        "{}",
                        format!("✖ Could not open folder '{}': {}", resolved.display(), e).red()
                    );
                }
            } else {
                println!(
                    "{}",
                    "⚠ Navigation into system directories is restricted in scb (only ~/ and mounted drives are allowed)."
                        .yellow()
                );
                println!(
                    "{}",
                    "💡 Use standard 'bash' if you need to inspect system folders like /etc or /var."
                        .cyan()
                );
            }
        }
        Err(_) => {
            println!(
                "{}",
                format!("✖ Folder '{}' does not exist.", target_path.display()).red()
            );
        }
    }
}

fn print_verb_hint(verb: &str) {
    let hint = match verb {
                "install" => "Did you mean: 'install app ' or 'install drivers'?",
                "remove" => "Did you mean: 'remove app '?",
                "update" => "Did you mean: 'update system'?",
                "repair" => "Did you mean: 'repair system'?",
                "clean" => "Did you mean: 'clean system'?",
                "reset" => "Did you mean: 'reset audio', 'reset network', or 'reset dns'?",
                "fix" => "Did you mean: 'fix time' or 'fix drive '?",
                "show" => "Did you mean: 'show wifi', 'show ip', or 'show appwaste'?",
                "check" => "Did you mean: 'check disk', 'check drives', 'check drive ', 'check hardware', 'check battery', 'check errors', or 'check blocked'?",
                "mount" => "Did you mean: 'mount drive '?",
                "unmount" => "Did you mean: 'unmount drive '?",
                "unlock" => "Did you mean: 'unlock drive '?",
                "find" => "Did you mean: 'find file '?",
                "extract" => "Did you mean: 'extract '?",
                "more" => "Did you mean: 'more '?",
                "allow" => "Did you mean: 'allow app  drive '?",
                _ => return,
                };
    println!("{}", format!("💡 {}", hint).cyan());
}
