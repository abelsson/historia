use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use nucleo_picker::PickerOptions;
use nucleo_picker::render::StrRenderer;

use historia::db::HistoryDb;
use historia::dedup::collapse_generic_commands;
use historia::scoring::{SearchContext, relevance_score};

pub fn run_search(dir: Option<String>, git_repo: Option<String>) -> io::Result<()> {
    let db = HistoryDb::open().map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    let commands = db
        .get_all_commands()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    let commands = collapse_generic_commands(commands);

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let ctx = SearchContext {
        directory: dir,
        git_repo,
        now,
    };

    let mut scored: Vec<_> = commands.iter().map(|r| (relevance_score(r, &ctx), r)).collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));

    // scored = scored.iter().take(10).map(|&x| x).collect();
    let mut picker = PickerOptions::new()
        .sort_results(false)
        .picker(StrRenderer);

    let injector = picker.injector();
    for (_, record) in &scored {
        let display = format!("{}  ({})", record.command, record.directory);
        injector.push(display);
    }

    match picker.pick()? {
        Some(selection) => {
            // Extract just the command part (before the double-space separator)
            let command = selection
                .split("  (")
                .next()
                .unwrap_or(selection.as_str());
            print!("{command}");
        }
        None => {}
    }

    Ok(())
}
