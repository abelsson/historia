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
}

impl HistoryDb {
    pub fn open() -> rusqlite::Result<Self> {
        let db_path = Self::db_path();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(&db_path)?;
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
                git_repo TEXT,
                timestamp INTEGER NOT NULL,
                exit_code INTEGER,
                hostname TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_timestamp ON commands(timestamp DESC);
            CREATE INDEX IF NOT EXISTS idx_command ON commands(command);",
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

        let hostname = gethostname();

        self.conn.execute(
            "INSERT INTO commands (command, directory, git_repo, timestamp, exit_code, hostname)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![command, directory, git_repo, timestamp, exit_code, hostname],
        )?;
        Ok(())
    }

    pub fn get_all_commands(&self) -> rusqlite::Result<Vec<CommandRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT command, directory, git_repo, timestamp, exit_code, hostname
             FROM commands ORDER BY timestamp DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(CommandRecord {
                command: row.get(0)?,
                directory: row.get(1)?,
                git_repo: row.get(2)?,
                timestamp: row.get(3)?,
                exit_code: row.get(4)?,
                hostname: row.get(5)?,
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
