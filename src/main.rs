mod cli;
mod commands;
mod completer;
mod help;
mod terminal;
mod utils;

use cli::{parse_and_execute, ScbPrompt};
use colored::*;
use completer::DynamicScbCompleter;
use reedline::{
    default_emacs_keybindings, DefaultHinter, Emacs, ExternalPrinter, FileBackedHistory, KeyCode,
    KeyModifiers, Reedline, ReedlineEvent, Signal,
};

fn main() {
    // Open a GUI terminal window if launched from a desktop shortcut
    terminal::ensure_terminal_window();

    print_banner();

    // Dynamic completer queries connected drives on the fly (handles USB hotplugging)
    let completer = Box::new(DynamicScbCompleter::new());
    let hinter = Box::new(
        DefaultHinter::default()
            .with_style(nu_ansi_term::Style::new().fg(nu_ansi_term::Color::DarkGray)),
    );

    let history_path = dirs::cache_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
        .join("scb_history.txt");

    let history = Box::new(
        FileBackedHistory::with_file(500, history_path.clone())
            .expect("Error initializing command history"),
    );

    let external_printer = ExternalPrinter::default();
    commands::drive::start_usb_automount_watcher(external_printer.clone());

    let mut keybindings = default_emacs_keybindings();
    keybindings.add_binding(
        KeyModifiers::CONTROL,
        KeyCode::Up,
        ReedlineEvent::ExecuteHostCommand("__toggle_window_size".into()),
    );

    let mut line_editor = Reedline::create()
        .with_completer(completer)
        .with_hinter(hinter)
        .with_history(history)
        .with_edit_mode(Box::new(Emacs::new(keybindings)))
        .with_external_printer(external_printer);

    let prompt = ScbPrompt;

    if let (Some(home), Ok(cwd)) = (dirs::home_dir(), std::env::current_dir()) {
        if !cli::is_allowed_user_path(&cwd, &home) {
            let _ = std::env::set_current_dir(&home);
        }
    }

    // Main interactive REPL loop
    loop {
        match line_editor.read_line(&prompt) {
            Ok(Signal::Success(buffer)) => {
                let trimmed = buffer.trim();

                if trimmed.is_empty() {
                    continue;
                }

                if trimmed == "__toggle_window_size" {
                    terminal::toggle_double_terminal_size();
                    continue;
                }

                // Resolve interactive history selection before executing
                let command_to_run = if trimmed.eq_ignore_ascii_case("history") {
                    match commands::maintenance::show_interactive_history(&history_path) {
                        Some(selected) => selected,
                        None => continue,
                    }
                } else {
                    trimmed.to_string()
                };

                // Returns false only when 'exit' is triggered
                if !parse_and_execute(&command_to_run) {
                    break;
                }
            }
            Ok(Signal::CtrlD) | Ok(Signal::CtrlC) => break,
            Err(err) => {
                eprintln!("{}", format!("✖ Input error: {:?}", err).red());
                break;
            }
        }
    }
}

fn print_banner() {
    println!(
        "{}",
        "Shax Command Box (scb) v0.1 — Plain-English System Shell, (c) DFPK 2026"
            .cyan()
            .bold()
    );
    println!(
        "{}\n",
        "Type 'help' for commands, use Tab to autocomplete, or 'exit' to quit.".dimmed()
    );
}
