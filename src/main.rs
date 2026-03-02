mod search;

use std::path::PathBuf;
use std::process;

use clap::{Parser, Subcommand};
use historia::{db, import, shell, detect_git_repo};

#[derive(Parser)]
#[command(name = "historia", about = "Shell history manager with fuzzy search")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Record a command (called by shell hook)
    Add {
        /// The command that was executed
        #[arg(long)]
        command: String,

        /// Working directory
        #[arg(long)]
        dir: String,

        /// Exit code of the command
        #[arg(long)]
        exit_code: Option<i32>,

        /// Git repository root (auto-detected if not provided)
        #[arg(long)]
        git_repo: Option<String>,
    },

    /// Interactive fuzzy search
    Search {
        /// Current working directory (for relevance ranking)
        #[arg(long)]
        dir: Option<String>,

        /// Current git repository root (for relevance ranking)
        #[arg(long)]
        git_repo: Option<String>,
    },

    /// Import history from zsh history file
    Import {
        /// Path to zsh history file (defaults to ~/.zsh_history)
        #[arg(long)]
        file: Option<PathBuf>,
    },

    /// Output shell integration script
    Init {
        /// Shell type (zsh or bash)
        shell: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add {
            command,
            dir,
            exit_code,
            git_repo,
        } => {
            let git_repo = git_repo.or_else(|| detect_git_repo(&dir));
            let db = match db::HistoryDb::open() {
                Ok(db) => db,
                Err(e) => {
                    eprintln!("historia: database error: {e}");
                    process::exit(1);
                }
            };

            if let Err(e) = db.add_command(&command, &dir, git_repo.as_deref(), exit_code) {
                eprintln!("historia: failed to add command: {e}");
                process::exit(1);
            }
        }

        Commands::Search { dir, git_repo } => {
            if let Err(e) = search::run_search(dir, git_repo) {
                eprintln!("historia: search error: {e}");
                process::exit(1);
            }
        }

        Commands::Import { file } => {
            let path = file.unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_default();
                PathBuf::from(home).join(".zsh_history")
            });

            let db = match db::HistoryDb::open() {
                Ok(db) => db,
                Err(e) => {
                    eprintln!("historia: database error: {e}");
                    process::exit(1);
                }
            };

            match import::import_zsh_history(&db, &path) {
                Ok(stats) => {
                    eprintln!(
                        "Imported {} commands ({} new, {} duplicates merged)",
                        stats.total,
                        stats.imported,
                        stats.total - stats.imported - stats.errors,
                    );
                    if stats.skipped_utf8 > 0 {
                        eprintln!("{} lines skipped (invalid UTF-8)", stats.skipped_utf8);
                    }
                    if stats.errors > 0 {
                        eprintln!("{} entries skipped due to errors", stats.errors);
                    }
                }
                Err(e) => {
                    eprintln!("historia: import failed: {e}");
                    process::exit(1);
                }
            }
        }

        Commands::Init { shell } => {
            print!("{}", shell::init_script(&shell));
        }
    }
}

