use std::io::Write;

use historia::db::HistoryDb;
use historia::import::import_zsh_history;

fn temp_db() -> (tempfile::TempDir, HistoryDb) {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("test.db");
    let db = HistoryDb::open_at(&db_path).unwrap();
    (dir, db)
}

fn write_history(content: &str) -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f.flush().unwrap();
    f
}

#[test]
fn import_extended_format() {
    let (_dir, db) = temp_db();
    let hist = write_history(
        ": 1700000000:0;ls -la\n\
         : 1700000010:0;git status\n\
         : 1700000020:5;cargo build\n",
    );

    let stats = import_zsh_history(&db, hist.path()).unwrap();
    assert_eq!(stats.total, 3);
    assert_eq!(stats.imported, 3);
    assert_eq!(stats.errors, 0);

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 3);
    assert_eq!(commands[0].command, "cargo build");
    assert_eq!(commands[0].timestamp, 1700000020);
}

#[test]
fn import_plain_format() {
    let (_dir, db) = temp_db();
    let hist = write_history("ls\npwd\necho hello\n");

    let stats = import_zsh_history(&db, hist.path()).unwrap();
    assert_eq!(stats.total, 3);
    assert_eq!(stats.imported, 3);
}

#[test]
fn import_mixed_format() {
    let (_dir, db) = temp_db();
    let hist = write_history(
        "plain command\n\
         : 1700000000:0;extended command\n",
    );

    let stats = import_zsh_history(&db, hist.path()).unwrap();
    assert_eq!(stats.total, 2);
    assert_eq!(stats.imported, 2);
}

#[test]
fn import_skips_empty_lines() {
    let (_dir, db) = temp_db();
    let hist = write_history("ls\n\n\npwd\n\n");

    let stats = import_zsh_history(&db, hist.path()).unwrap();
    assert_eq!(stats.total, 2);
}

#[test]
fn import_deduplicates() {
    let (_dir, db) = temp_db();
    let hist = write_history(
        ": 1700000000:0;ls\n\
         : 1700000010:0;ls\n\
         : 1700000020:0;ls\n",
    );

    let stats = import_zsh_history(&db, hist.path()).unwrap();
    assert_eq!(stats.total, 3);

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands.len(), 1);
    // Should keep the latest timestamp
    assert_eq!(commands[0].timestamp, 1700000020);
}

#[test]
fn import_preserves_semicolons_in_commands() {
    let (_dir, db) = temp_db();
    let hist = write_history(": 1700000000:0;echo foo; echo bar\n");

    import_zsh_history(&db, hist.path()).unwrap();

    let commands = db.get_all_commands().unwrap();
    assert_eq!(commands[0].command, "echo foo; echo bar");
}

#[test]
fn import_nonexistent_file_returns_error() {
    let (_dir, db) = temp_db();
    let result = import_zsh_history(&db, std::path::Path::new("/nonexistent/.zsh_history"));
    assert!(result.is_err());
}
