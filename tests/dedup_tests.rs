use historia::db::CommandRecord;
use historia::dedup::collapse_generic_commands;

fn make_record(
    command: &str,
    directory: &str,
    git_repo: Option<&str>,
    timestamp: i64,
    exit_code: Option<i32>,
    count: i64,
) -> CommandRecord {
    CommandRecord {
        command: command.to_string(),
        directory: directory.to_string(),
        git_repo: git_repo.map(|s| s.to_string()),
        timestamp,
        exit_code,
        hostname: None,
        count,
    }
}

#[test]
fn collapses_command_in_three_or_more_directories() {
    let commands = vec![
        make_record("git status", "/proj/a", Some("/proj/a"), 100, Some(0), 5),
        make_record("git status", "/proj/b", Some("/proj/b"), 200, Some(0), 3),
        make_record("git status", "/proj/c", Some("/proj/c"), 150, Some(1), 2),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 1);

    let collapsed = &result[0];
    assert_eq!(collapsed.command, "git status");
    assert_eq!(collapsed.count, 10); // 5 + 3 + 2
    assert_eq!(collapsed.timestamp, 200); // max
    assert_eq!(collapsed.directory, "/proj/b"); // from max timestamp
    assert_eq!(collapsed.exit_code, Some(0)); // from max timestamp row
    assert_eq!(collapsed.git_repo, None); // cleared for generics
}

#[test]
fn keeps_command_in_two_directories_separate() {
    let commands = vec![
        make_record("cargo build", "/proj/a", Some("/proj/a"), 100, Some(0), 5),
        make_record("cargo build", "/proj/b", Some("/proj/b"), 200, Some(0), 3),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 2);
}

#[test]
fn seed_generic_collapses_even_in_one_directory() {
    let commands = vec![
        make_record("cat foo.txt", "/home/user", None, 100, Some(0), 1),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].git_repo, None);
}

#[test]
fn seed_generic_collapses_across_two_directories() {
    let commands = vec![
        make_record("ls -la", "/home/user", None, 100, Some(0), 3),
        make_record("ls -la", "/tmp", None, 200, Some(0), 7),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].count, 10);
    assert_eq!(result[0].timestamp, 200);
    assert_eq!(result[0].directory, "/tmp");
}

#[test]
fn mixed_generic_and_project_commands() {
    let commands = vec![
        make_record("ls", "/a", None, 100, Some(0), 1),
        make_record("ls", "/b", None, 200, Some(0), 1),
        make_record("cargo build", "/proj", Some("/proj"), 300, Some(0), 5),
        make_record("cargo build", "/other", Some("/other"), 250, Some(0), 2),
    ];

    let result = collapse_generic_commands(commands);
    // ls collapsed (seed generic), cargo build kept separate (2 dirs < threshold)
    assert_eq!(result.len(), 3);

    let cargo_entries: Vec<_> = result.iter().filter(|r| r.command == "cargo build").collect();
    assert_eq!(cargo_entries.len(), 2);

    let ls_entries: Vec<_> = result.iter().filter(|r| r.command == "ls").collect();
    assert_eq!(ls_entries.len(), 1);
    assert_eq!(ls_entries[0].count, 2);
}

#[test]
fn collapsed_entry_uses_most_recent_exit_code() {
    let commands = vec![
        make_record("grep pattern", "/a", None, 100, Some(0), 1),
        make_record("grep pattern", "/b", None, 300, Some(1), 1),
        make_record("grep pattern", "/c", None, 200, Some(0), 1),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 1);
    // exit_code from the row with timestamp=300
    assert_eq!(result[0].exit_code, Some(1));
}

#[test]
fn non_seed_command_in_many_dirs_gets_collapsed() {
    // "terraform plan" is not in the seed list, but if it appears in 3+ dirs it collapses
    let commands = vec![
        make_record("terraform plan", "/infra/a", None, 100, Some(0), 1),
        make_record("terraform plan", "/infra/b", None, 200, Some(0), 1),
        make_record("terraform plan", "/infra/c", None, 300, Some(0), 1),
    ];

    let result = collapse_generic_commands(commands);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].count, 3);
}

#[test]
fn empty_input_returns_empty() {
    let result = collapse_generic_commands(vec![]);
    assert!(result.is_empty());
}

#[test]
fn different_commands_same_first_word_treated_independently() {
    // "ls" and "ls -la" are different command texts
    let commands = vec![
        make_record("ls", "/a", None, 100, Some(0), 1),
        make_record("ls -la", "/b", None, 200, Some(0), 1),
    ];

    let result = collapse_generic_commands(commands);
    // Both are seed-generic (first word is "ls"), but they're different command texts
    // so they collapse independently — still 2 entries
    assert_eq!(result.len(), 2);
}
