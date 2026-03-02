pub mod db;
pub mod dedup;
pub mod import;
pub mod scoring;
pub mod shell;

use std::path::Path;

pub fn detect_git_repo(dir: &str) -> Option<String> {
    let mut path = Path::new(dir);
    loop {
        if path.join(".git").exists() {
            return Some(path.to_string_lossy().into_owned());
        }
        path = path.parent()?;
    }
}
