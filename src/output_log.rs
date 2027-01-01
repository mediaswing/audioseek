//! The download record: `output.log` in the app's data folder, beside the
//! debug log. Each run of Download All adds an entry to the end: a dated line
//! counting what was downloaded and what failed, then a line for each episode
//! or feed that failed. Unlike the debug log it is kept between runs of the app.

use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::download::Summary;
use crate::i18n::{t, yes_no};

pub const OUTPUT_FILE: &str = "output.log";

/// Adds `summary`'s entry, dated `now`, to the end of the record at `path`,
/// making the file and its folder if need be.
pub fn append(path: &Path, summary: &Summary, now: SystemTime) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(entry(summary, now).as_bytes())
}

/// One run's entry, ending in a newline.
fn entry(summary: &Summary, now: SystemTime) -> String {
    let mut text = t!(
        "record-run",
        time = timestamp(now),
        stopped = yes_no(summary.stopped),
        downloaded = summary.downloaded,
        failed = summary.failed,
        skipped = summary.skipped,
        feeds = summary.failed_feeds,
    );
    text.push('\n');
    for failure in &summary.failures {
        // A podcast the OPML file gives no title is called by its feed's address.
        text.push_str(&format!("    {}\n", crate::logging::shorten_addresses(&one_line(failure))));
    }
    text
}

/// `text` on one line, as titles from feeds can have line breaks in them,
/// which would make a failure look like the start of another entry.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `now` as `2026-12-08 14:02 UTC`.
fn timestamp(now: SystemTime) -> String {
    let seconds = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    let minutes = seconds % 86_400 / 60;
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", minutes / 60, minutes % 60)
}

/// The date `days` days after 1970-01-01, by Howard Hinnant's algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn dates_each_entry_in_utc() {
        assert_eq!(timestamp(at(0)), "1970-01-01 00:00 UTC");
        // 2024-02-29, a leap day, at 23:59.
        assert_eq!(timestamp(at(1_709_251_140)), "2024-02-29 23:59 UTC");
        assert_eq!(timestamp(at(1_796_738_520)), "2026-12-08 14:02 UTC");
    }

    #[test]
    fn counts_the_run_then_names_each_failure() {
        let summary = Summary {
            downloaded: 3,
            skipped: 12,
            failed: 1,
            failed_feeds: 1,
            stopped: false,
            declined: false,
            failures: vec![
                "Show: 2024-03-04.mp3 could not be downloaded.".to_owned(),
                "Other\n  Show: the feed\r\ncould not be read.".to_owned(),
            ],
        };
        assert_eq!(
            entry(&summary, at(1_796_738_520)),
            "2026-12-08 14:02 UTC Finished: 3 downloaded, 1 failed, 12 already downloaded, 1 feed could not be \
             read\n    Show: 2024-03-04.mp3 could not be downloaded.\n    Other Show: the feed could not be read.\n"
        );
    }

    #[test]
    fn adds_to_the_end_instead_of_starting_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new folder").join(OUTPUT_FILE);
        append(&path, &Summary { downloaded: 2, ..Summary::default() }, at(0)).unwrap();
        append(&path, &Summary { stopped: true, ..Summary::default() }, at(60)).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "1970-01-01 00:00 UTC Finished: 2 downloaded, 0 failed, 0 already downloaded, 0 feeds could not be read\n\
             1970-01-01 00:01 UTC Stopped: 0 downloaded, 0 failed, 0 already downloaded, 0 feeds could not be read\n"
        );
    }
}
