use std::collections::{HashMap, HashSet};

use crate::db::CommandRecord;

const GENERIC_DIR_THRESHOLD: usize = 3;

const SEED_GENERICS: &[&str] = &[
    "ls", "cd", "pwd", "cat", "echo", "mkdir", "rmdir", "rm", "cp", "mv",
    "touch", "head", "tail", "less", "more", "grep", "find", "wc",
    "sort", "uniq", "cut", "tr", "sed", "awk", "chmod", "chown",
    "ps", "kill", "top", "htop", "df", "du", "free", "which", "whoami",
    "date", "cal", "man", "clear", "true", "false", "exit",
];

fn is_seed_generic(command: &str) -> bool {
    let first_word = command.split_whitespace().next().unwrap_or("");
    SEED_GENERICS.contains(&first_word)
}

pub fn collapse_generic_commands(commands: Vec<CommandRecord>) -> Vec<CommandRecord> {
    // Build set of generic command texts (owned) before consuming commands
    let generic_commands: HashSet<String> = {
        let mut dir_counts: HashMap<&str, HashSet<&str>> = HashMap::new();
        for cmd in &commands {
            dir_counts
                .entry(&cmd.command)
                .or_default()
                .insert(&cmd.directory);
        }
        dir_counts
            .into_iter()
            .filter(|(cmd, dirs)| dirs.len() >= GENERIC_DIR_THRESHOLD || is_seed_generic(cmd))
            .map(|(cmd, _)| cmd.to_string())
            .collect()
    };

    let mut collapsed: HashMap<String, CommandRecord> = HashMap::new();
    let mut result: Vec<CommandRecord> = Vec::new();

    for cmd in commands {
        if generic_commands.contains(&cmd.command) {
            collapsed
                .entry(cmd.command.clone())
                .and_modify(|existing| {
                    existing.count += cmd.count;
                    if cmd.timestamp > existing.timestamp {
                        existing.timestamp = cmd.timestamp;
                        existing.directory = cmd.directory.clone();
                        existing.exit_code = cmd.exit_code;
                    }
                })
                .or_insert(CommandRecord {
                    git_repo: None,
                    ..cmd
                });
        } else {
            result.push(cmd);
        }
    }

    result.extend(collapsed.into_values());
    result
}
