use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use rusqlite::{Connection, params};

pub struct HistoryDb {
    conn: Connection,
}

pub struct CommandRecord {
    pub command: String,
    pub directory: String,
    pub git_repo: Option<String>,
    pub timestamp: i64,
    pub exit_code: Option<i32>,
    pub hostname: Option<String>,
    pub count: i64,
}

impl HistoryDb {
    pub fn open() -> rusqlite::Result<Self> {
        let db_path = Self::db_path();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        Self::open_at(&db_path)
    }

    pub fn open_at(path: &PathBuf) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn db_path() -> PathBuf {
        if let Some(proj_dirs) = ProjectDirs::from("", "", "historia") {
            proj_dirs.data_dir().join("history.db")
        } else {
            PathBuf::from("historia.db")
        }
    }

    fn migrate(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS commands (
                id INTEGER PRIMARY KEY,
                command TEXT NOT NULL,
                directory TEXT NOT NULL,
                git_repo TEXT NOT NULL DEFAULT '',
                timestamp INTEGER NOT NULL,
                exit_code INTEGER,
                hostname TEXT NOT NULL DEFAULT '',
                count INTEGER NOT NULL DEFAULT 1
            );
            CREATE INDEX IF NOT EXISTS idx_timestamp ON commands(timestamp DESC);
            CREATE INDEX IF NOT EXISTS idx_command ON commands(command);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_dedup
                ON commands(command, directory, git_repo, hostname);",
        )
    }

    pub fn add_command(
        &self,
        command: &str,
        directory: &str,
        git_repo: Option<&str>,
        exit_code: Option<i32>,
    ) -> rusqlite::Result<()> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let hostname = gethostname().unwrap_or_default();
        self.insert_command(command, directory, git_repo, exit_code, timestamp, &hostname)
    }

    pub fn import_command(
        &self,
        command: &str,
        directory: &str,
        timestamp: i64,
    ) -> rusqlite::Result<()> {
        let hostname = gethostname().unwrap_or_default();
        self.insert_command(command, directory, None, None, timestamp, &hostname)
    }

    fn insert_command(
        &self,
        command: &str,
        directory: &str,
        git_repo: Option<&str>,
        exit_code: Option<i32>,
        timestamp: i64,
        hostname: &str,
    ) -> rusqlite::Result<()> {
        let git_repo = git_repo.unwrap_or("");

        self.conn.execute(
            "INSERT INTO commands (command, directory, git_repo, timestamp, exit_code, hostname, count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)
             ON CONFLICT(command, directory, git_repo, hostname)
             DO UPDATE SET count = count + 1, timestamp = MAX(timestamp, ?4), exit_code = ?5",
            params![command, directory, git_repo, timestamp, exit_code, hostname],
        )?;
        Ok(())
    }

    pub fn get_all_commands(&self) -> rusqlite::Result<Vec<CommandRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT command, directory, git_repo, timestamp, exit_code, hostname, count
             FROM commands ORDER BY timestamp DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            let git_repo: String = row.get(2)?;
            let hostname: String = row.get(5)?;
            Ok(CommandRecord {
                command: row.get(0)?,
                directory: row.get(1)?,
                git_repo: if git_repo.is_empty() { None } else { Some(git_repo) },
                timestamp: row.get(3)?,
                exit_code: row.get(4)?,
                hostname: if hostname.is_empty() { None } else { Some(hostname) },
                count: row.get(6)?,
            })
        })?;

        rows.collect()
    }
}

fn gethostname() -> Option<String> {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
}
