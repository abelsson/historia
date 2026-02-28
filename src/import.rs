use std::fs;
use std::io;
use std::path::Path;

use crate::db::HistoryDb;

pub fn import_zsh_history(db: &HistoryDb, path: &Path) -> io::Result<ImportStats> {
    let bytes = fs::read(path)
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    let content = String::from_utf8_lossy(&bytes);

    let home = std::env::var("HOME").unwrap_or_default();
    let mut stats = ImportStats::default();

    for line in content.lines() {
        // Skip lines that contained invalid UTF-8 (replaced with U+FFFD)
        if line.contains('\u{FFFD}') {
            stats.skipped_utf8 += 1;
            continue;
        }
        let (timestamp, command) = parse_zsh_line(line);

        let command = command.trim();
        if command.is_empty() {
            continue;
        }

        stats.total += 1;

        let result = db.import_command(command, &home, timestamp);
        match result {
            Ok(()) => stats.imported += 1,
            Err(e) => {
                stats.errors += 1;
                if stats.errors <= 3 {
                    eprintln!("historia: skipping entry: {e}");
                }
            }
        }
    }

    Ok(stats)
}

/// Parse a zsh history line. Returns (timestamp, command).
///
/// Supports two formats:
/// - Extended: `: 1677830400:0;command`
/// - Plain: `command`
fn parse_zsh_line(line: &str) -> (i64, &str) {
    if let Some(rest) = line.strip_prefix(": ") {
        // Extended format: `: timestamp:elapsed;command`
        if let Some(semi_pos) = rest.find(';') {
            let meta = &rest[..semi_pos];
            let command = &rest[semi_pos + 1..];
            if let Some(ts_str) = meta.split(':').next() {
                if let Ok(ts) = ts_str.parse::<i64>() {
                    return (ts, command);
                }
            }
        }
    }
    // Plain format or unparseable: use timestamp 0
    (0, line)
}

#[derive(Default)]
pub struct ImportStats {
    pub total: usize,
    pub imported: usize,
    pub errors: usize,
    pub skipped_utf8: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_extended_format() {
        let (ts, cmd) = parse_zsh_line(": 1677830400:0;ls -la");
        assert_eq!(ts, 1677830400);
        assert_eq!(cmd, "ls -la");
    }

    #[test]
    fn parse_extended_with_elapsed() {
        let (ts, cmd) = parse_zsh_line(": 1677830400:15;cargo build --release");
        assert_eq!(ts, 1677830400);
        assert_eq!(cmd, "cargo build --release");
    }

    #[test]
    fn parse_plain_format() {
        let (ts, cmd) = parse_zsh_line("git status");
        assert_eq!(ts, 0);
        assert_eq!(cmd, "git status");
    }

    #[test]
    fn parse_command_with_semicolons() {
        let (ts, cmd) = parse_zsh_line(": 1677830400:0;echo foo; echo bar");
        assert_eq!(ts, 1677830400);
        assert_eq!(cmd, "echo foo; echo bar");
    }

    #[test]
    fn parse_malformed_extended() {
        let (ts, cmd) = parse_zsh_line(": not_a_number:0;ls");
        assert_eq!(ts, 0);
        assert_eq!(cmd, ": not_a_number:0;ls");
    }
}
