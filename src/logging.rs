//! The debug log: `audioseek.log` in the app's data folder, begun
//! afresh each time the app starts. It holds what the app did and what went
//! wrong. Only this app's own messages are kept at info level, because
//! libraries may log requests; other crates' warnings and errors still appear.
//! Of a web address only the site is kept, as people may share the log, and the
//! rest of a paid podcast's address can be all it takes to listen to it.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use log::{Level, LevelFilter, Log, Metadata, Record};

pub const LOG_FILE: &str = "audioseek.log";

static LOGGER: FileLogger = FileLogger { file: Mutex::new(None) };

struct FileLogger {
    file: Mutex<Option<File>>,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.target().starts_with(env!("CARGO_CRATE_NAME")) || metadata.level() <= Level::Warn
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let text = shorten_addresses(&record.args().to_string());
        let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Ok(mut file) = self.file.lock()
            && let Some(file) = file.as_mut()
        {
            let _ = writeln!(file, "{seconds} {:<5} {}: {text}", record.level(), record.target());
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = self.file.lock()
            && let Some(file) = file.as_mut()
        {
            let _ = file.flush();
        }
    }
}

/// `text` with only the site left of each web address in it, as in
/// `https://example.com/…`. Names and passwords before the site go too.
pub fn shorten_addresses(text: &str) -> String {
    // The same length as `text`, so that places in one are places in the other.
    let lower = text.to_ascii_lowercase();
    let mut out = String::new();
    let mut done = 0;
    while let Some(scheme) =
        ["http://", "https://"].iter().filter_map(|s| Some((lower[done..].find(s)?, s.len()))).min()
    {
        let site = done + scheme.0 + scheme.1;
        out.push_str(&text[done..site]);
        let ends = |c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>');
        let address = text[site..].split(ends).next().unwrap_or_default();
        // Punctuation after the address isn't part of it.
        let address = address.trim_end_matches(['.', ',', ';', ':', ')', '\'']);
        let host = address.split(['/', '?', '#', '\\']).next().unwrap_or_default();
        out.push_str(host.rsplit('@').next().unwrap_or_default());
        if host.len() < address.len() {
            out.push_str("/…");
        }
        done = site + address.len();
    }
    out.push_str(&text[done..]);
    out
}

/// Starts the log in `dir`. Returns the log's path.
pub fn init(dir: &Path) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(LOG_FILE);
    let file = File::create(&path)?;
    *LOGGER.file.lock().map_err(|_| anyhow::anyhow!("the log is unusable"))? = Some(file);
    // Only fails if a logger is already set, as it is on a second call.
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(LevelFilter::Info);
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_site_of_an_address() {
        for (text, kept) in [
            ("Removed Show (https://e.com/feed?auth=secret).", "Removed Show (https://e.com/…)."),
            (
                "HTTPS://me:secret@e.com:8080/a and http://f.com?k=secret, é",
                "HTTPS://e.com:8080/… and http://f.com/…, é",
            ),
            ("https://e.com/a(secret)b/c failed", "https://e.com/… failed"),
            ("See https://e.com.", "See https://e.com."),
            ("No address: http or C:\\Users", "No address: http or C:\\Users"),
        ] {
            assert_eq!(shorten_addresses(text), kept);
        }
    }
}
