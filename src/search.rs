use std::io;

use nucleo_picker::Picker;
use nucleo_picker::fill::fill_as_string;

use crate::db::HistoryDb;

pub fn run_search() -> io::Result<()> {
    let db = HistoryDb::open().map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    let commands = db
        .get_all_commands()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let mut picker: Picker<String> = Picker::default();

    let injector = picker.injector();
    for record in &commands {
        let display = format!("{}  ({})", record.command, record.directory);
        injector.push(display, fill_as_string);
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
