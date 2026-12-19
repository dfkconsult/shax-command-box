use crate::commands;
use reedline::{Completer, Span, Suggestion};

const BASE_COMMANDS: &[&str] = &[
    "install app ",
    "install drivers",
    "remove app ",
    "update system",
    "repair system",
    "clean system",
    "reset audio",
    "reset network",
    "reset dns",
    "fix time",
    "fix drive ",
    "show wifi",
    "show ip",
    "show appwaste",
    "check disk",
    "check drives",
    "check drive ",
    "check hardware",
    "check errors",
    "check blocked",
    "check battery",
    "mount drive ",
    "unmount drive ",
    "unlock drive ",
    "list",
    "find file ",
    "extract ",
    "more ",
    "allow app ",
    "memwaste",
    "history",
    "help",
    "exit",
];

const DRIVE_PREFIXES: &[&str] = &[
    "check drive ",
    "mount drive ",
    "unmount drive ",
    "fix drive ",
    "unlock drive ",
];

pub struct DynamicScbCompleter;

impl DynamicScbCompleter {
    pub fn new() -> Self {
        Self
    }
}

impl Completer for DynamicScbCompleter {
    fn complete(&mut self, line: &str, pos: usize) -> Vec<Suggestion> {
        let prefix = &line[..pos];
        let mut candidates: Vec<String> = BASE_COMMANDS.iter().map(|s| s.to_string()).collect();

        // Only query live block devices when completing a drive-related command
        let lower = prefix.to_lowercase();
        if DRIVE_PREFIXES
            .iter()
            .any(|p| lower.starts_with(p) || p.starts_with(&lower))
        {
            let drives = commands::drive::get_drive_completion_names();
            for p in DRIVE_PREFIXES {
                for d in &drives {
                    candidates.push(format!("{}{}", p, d));
                }
            }
        }

        candidates
            .into_iter()
            .filter(|cmd| cmd.starts_with(prefix))
            .map(|value| Suggestion {
                value,
                description: None,
                style: None,
                extra: None,
                span: Span::new(0, pos),
                append_whitespace: false,
            })
            .collect()
    }
}
