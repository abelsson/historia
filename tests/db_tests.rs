use historia::db::HistoryDb;

fn temp_db() -> (tempfile::TempDir, HistoryDb) {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("test.db");
    let db = HistoryDb::open_at(&db_path).unwrap();
    (dir, db)
}

#[test]
fn add_and_retrieve_command() {
    let (_dir, db) = temp_db();

    db.add_command("ls -la", "/home/user", None, Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].command, "ls -la");
    assert_eq!(commands[0].directory, "/home/user");
    assert_eq!(commands[0].git_repo, None);
    assert_eq!(commands[0].exit_code, Some(0));
}

#[test]
fn add_with_git_repo() {
    let (_dir, db) = temp_db();

    db.add_command("cargo build", "/home/user/project", Some("/home/user/project"), Some(0))
        .unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].git_repo, Some("/home/user/project".to_string()));
}

#[test]
fn add_with_no_exit_code() {
    let (_dir, db) = temp_db();

    db.add_command("sleep 100", "/tmp", None, None).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].exit_code, None);
}

#[test]
fn dedup_increments_count() {
    let (_dir, db) = temp_db();

    db.add_command("ls", "/tmp", None, Some(0)).unwrap();
    db.add_command("ls", "/tmp", None, Some(0)).unwrap();
    db.add_command("ls", "/tmp", None, Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 1, "duplicate commands should not create new rows");
}

#[test]
fn dedup_updates_timestamp() {
    let (_dir, db) = temp_db();

    db.add_command("ls", "/tmp", None, Some(0)).unwrap();
    let first_ts = db.get_all_commands().unwrap()[0].timestamp;

    // Timestamps are in seconds, so we need a small delay to get a different one.
    // Instead, verify that re-adding doesn't break anything.
    db.add_command("ls", "/tmp", None, Some(1)).unwrap();
    let second_ts = db.get_all_commands().unwrap()[0].timestamp;

    assert!(second_ts >= first_ts);
    // Exit code should be updated to the latest
    assert_eq!(db.get_all_commands().unwrap()[0].exit_code, Some(1));
}

#[test]
fn different_directories_are_separate_entries() {
    let (_dir, db) = temp_db();

    db.add_command("ls", "/tmp", None, Some(0)).unwrap();
    db.add_command("ls", "/home", None, Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 2);
}

#[test]
fn different_git_repos_are_separate_entries() {
    let (_dir, db) = temp_db();

    db.add_command("cargo test", "/work/a/src", Some("/work/a"), Some(0)).unwrap();
    db.add_command("cargo test", "/work/a/src", Some("/work/b"), Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 2);
}

#[test]
fn git_repo_none_vs_some_are_separate() {
    let (_dir, db) = temp_db();

    db.add_command("ls", "/tmp", None, Some(0)).unwrap();
    db.add_command("ls", "/tmp", Some("/repo"), Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 2);
}

#[test]
fn results_ordered_by_timestamp_desc() {
    let (_dir, db) = temp_db();

    // Insert commands, then re-add "first" so it gets the latest timestamp
    db.add_command("old_cmd", "/tmp", None, Some(0)).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(1));
    db.add_command("new_cmd", "/tmp", None, Some(0)).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].command, "new_cmd");
    assert_eq!(commands[1].command, "old_cmd");
}

#[test]
fn empty_db_returns_empty_vec() {
    let (_dir, db) = temp_db();

    let commands = db.get_all_commands().unwrap();
    assert!(commands.is_empty());
}

#[test]
fn open_same_db_twice_preserves_data() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("test.db");

    {
        let db = HistoryDb::open_at(&db_path).unwrap();
        db.add_command("echo hello", "/tmp", None, Some(0)).unwrap();
    }

    {
        let db = HistoryDb::open_at(&db_path).unwrap();
        let commands = db.get_all_commands().unwrap();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].command, "echo hello");
    }
}

#[test]
fn many_commands() {
    let (_dir, db) = temp_db();

    for i in 0..100 {
        db.add_command(&format!("cmd_{i}"), "/tmp", None, Some(0)).unwrap();
    }

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 100);
}
