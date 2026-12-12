//! What each episode's file is called: its publication date and time, as
//! `05-03-24-14-30.mp3` (see [`crate::feed::PubDate::file_stem`]). A second
//! episode at the same minute is `05-03-24-14-30 (2).mp3`, and so on, counting
//! from the earliest, so the names stay the same when new episodes come out and
//! episodes already downloaded are recognised.
//!
//! Before 1.1.0 files were named by date alone, as `2024-03-05.mp3`, with
//! `(2)` for a second episode on the same day. Each episode keeps the name it
//! would have had then, so that a file under it can be renamed.

use std::collections::{HashMap, HashSet};

use crate::feed::Episode;

/// An episode with the name its file will have, extension included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub episode: Episode,
    pub file_name: String,
    /// The name it had before 1.1.0, if different.
    pub old_name: Option<String>,
}

/// Names the episodes of one podcast, oldest first. Undated episodes go last,
/// named after their titles, as there is no date to name them by.
pub fn plan(episodes: &[Episode]) -> Vec<Planned> {
    // Feeds list the newest first, so among episodes with the same date and
    // time, the later one in the feed is the older.
    let mut ordered: Vec<&Episode> = episodes.iter().rev().collect();
    ordered.sort_by_key(|e| (e.date.is_none(), e.date));
    let mut per_day: HashMap<String, usize> = HashMap::new();
    let mut taken: HashMap<String, usize> = HashMap::new();
    ordered
        .into_iter()
        .map(|episode| {
            let ext = extension(&episode.url, episode.mime.as_deref());
            let (stem, old_name) = match episode.date {
                Some(date) => {
                    let day = date.iso();
                    let count = per_day.entry(day.clone()).or_default();
                    *count += 1;
                    let old = if *count == 1 { day } else { format!("{day} ({count})") };
                    (date.file_stem(), Some(format!("{old}.{ext}")))
                }
                None => (format!("Undated - {}", safe_name(&episode.title, "Episode")), None),
            };
            // Two episodes at the same minute, or undated ones with the same
            // title, still need two files.
            let seen = taken.entry(stem.to_lowercase()).or_default();
            *seen += 1;
            let stem = if *seen == 1 { stem } else { format!("{stem} ({seen})") };
            Planned { episode: episode.clone(), file_name: format!("{stem}.{ext}"), old_name }
        })
        .collect()
}

/// The file's extension: the one on the end of its address, or else the one
/// its type calls for, or else `mp3`, as most podcasts are.
pub fn extension(url: &str, mime: Option<&str>) -> String {
    let from_url = url::Url::parse(url).ok().and_then(|u| {
        let last = u.path_segments()?.next_back()?.to_owned();
        let (_, ext) = last.rsplit_once('.')?;
        let ext = ext.to_ascii_lowercase();
        // "episode.2024" ends in a number, not an extension.
        let looks_right = ext.len() <= 5
            && ext.bytes().all(|b| b.is_ascii_alphanumeric())
            && ext.bytes().any(|b| b.is_ascii_alphabetic());
        (looks_right && !is_page(&ext)).then_some(ext)
    });
    if let Some(ext) = from_url {
        return ext;
    }
    let mime = mime.unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    match mime.as_str() {
        "audio/mp4" | "audio/x-m4a" | "audio/m4a" | "audio/aac" | "audio/x-aac" => "m4a",
        "video/mp4" | "video/x-m4v" => "mp4",
        "video/quicktime" => "mov",
        "audio/ogg" | "application/ogg" | "audio/vorbis" => "ogg",
        "audio/opus" => "opus",
        "audio/flac" | "audio/x-flac" => "flac",
        "audio/wav" | "audio/x-wav" | "audio/wave" => "wav",
        "audio/webm" | "video/webm" => "webm",
        "application/pdf" => "pdf",
        _ => "mp3",
    }
    .to_owned()
}

/// Addresses ending like a web page or script say nothing about the file.
fn is_page(ext: &str) -> bool {
    matches!(ext, "html" | "htm" | "php" | "asp" | "aspx" | "jsp" | "cgi")
}

/// A folder name for a podcast, from its title, that isn't in `taken`. Two
/// podcasts whose titles come out the same get `(2)` and so on, so they never
/// share a folder: if they did, one's episodes would be taken for the other's.
/// Names differing only in capitals count as the same, as macOS and Windows see
/// them, so `taken` holds them in lower case.
pub fn folder_name(title: &str, taken: &HashSet<String>) -> String {
    let base = safe_name(title, "Podcast");
    (1..)
        .map(|number| if number == 1 { base.clone() } else { format!("{base} ({number})") })
        .find(|name| !taken.contains(&name.to_lowercase()))
        .expect("some number is free")
}

/// A name that every system can use for a file or folder: no characters
/// Windows forbids, no names it reserves, and not too long. `fallback` is used
/// if nothing is left.
pub fn safe_name(text: &str, fallback: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut name: String = cleaned.chars().take(100).collect();
    // Windows drops dots and spaces from the end of a name.
    while name.ends_with(['.', ' ']) {
        name.pop();
    }
    while name.starts_with('.') {
        name.remove(0);
    }
    if name.is_empty() {
        return fallback.to_owned();
    }
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        name.push('_');
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::PubDate;

    fn episode(title: &str, url: &str, date: Option<(u8, u32)>) -> Episode {
        Episode {
            title: title.into(),
            url: url.into(),
            mime: None,
            date: date.map(|(day, seconds)| PubDate { year: 2024, month: 3, day, seconds }),
            length: None,
        }
    }

    #[test]
    fn names_files_by_date_and_time_counting_from_the_earliest() {
        // Newest first, as feeds have them.
        let episodes = [
            episode("Evening, a second later", "https://e.com/d.mp3", Some((5, 70001))),
            episode("Evening", "https://e.com/c.mp3", Some((5, 70000))),
            episode("Morning", "https://e.com/b.m4a", Some((5, 30000))),
            episode("Yesterday", "https://e.com/a", Some((4, 0))),
            episode("Lost: date?", "https://e.com/x.mp3", None),
            episode("Lost: date?", "https://e.com/y.mp3", None),
        ];
        let planned = plan(&episodes);
        let names: Vec<&str> = planned.iter().map(|p| p.file_name.as_str()).collect();
        assert_eq!(
            names,
            [
                "04-03-24-00-00.mp3",
                "05-03-24-08-20.m4a",
                "05-03-24-19-26.mp3",
                "05-03-24-19-26 (2).mp3",
                "Undated - Lost date.mp3",
                "Undated - Lost date (2).mp3"
            ]
        );
        let old: Vec<Option<&str>> = planned.iter().map(|p| p.old_name.as_deref()).collect();
        assert_eq!(
            old,
            [
                Some("2024-03-04.mp3"),
                Some("2024-03-05.m4a"),
                Some("2024-03-05 (2).mp3"),
                Some("2024-03-05 (3).mp3"),
                None,
                None
            ]
        );
    }

    #[test]
    fn names_the_year_by_its_last_two_digits() {
        let date = PubDate { year: 2009, month: 12, day: 31, seconds: 23 * 3600 + 59 * 60 + 59 };
        assert_eq!(date.file_stem(), "31-12-09-23-59");
    }

    #[test]
    fn a_new_episode_leaves_the_old_names_alone() {
        let old =
            [episode("B", "https://e.com/b.mp3", Some((5, 2))), episode("A", "https://e.com/a.mp3", Some((5, 1)))];
        let mut new = vec![episode("C", "https://e.com/c.mp3", Some((5, 3)))];
        new.extend(old.iter().cloned());
        let before = plan(&old);
        let after = plan(&new);
        assert_eq!(after[..2], before[..]);
        assert_eq!(after[2].file_name, "05-03-24-00-00 (3).mp3");
    }

    #[test]
    fn finds_the_extension() {
        assert_eq!(extension("https://e.com/show/ep1.MP3?token=abc", None), "mp3");
        assert_eq!(extension("https://e.com/download.php?id=4", Some("audio/x-m4a")), "m4a");
        assert_eq!(extension("https://e.com/ep/12", Some("video/mp4; codecs=avc1")), "mp4");
        assert_eq!(extension("https://e.com/ep/12", None), "mp3");
        assert_eq!(extension("https://e.com/ep.weird-thing", Some("audio/ogg")), "ogg");
        assert_eq!(extension("https://e.com/episode.2024", Some("audio/x-m4a")), "m4a");
        assert_eq!(extension("https://e.com/show.m4a", None), "m4a");
    }

    #[test]
    fn podcasts_with_the_same_name_get_folders_of_their_own() {
        let mut taken = HashSet::new();
        let names: Vec<String> = ["News", "Sport", "news", "News?", "News (2)"]
            .into_iter()
            .map(|title| {
                let name = folder_name(title, &taken);
                taken.insert(name.to_lowercase());
                name
            })
            .collect();
        assert_eq!(names, ["News", "Sport", "news (2)", "News (3)", "News (2) (2)"]);
    }

    #[test]
    fn makes_names_safe() {
        assert_eq!(safe_name("AC/DC: Live?  ", "x"), "AC DC Live");
        assert_eq!(safe_name("...", "Podcast"), "Podcast");
        assert_eq!(safe_name("con", "x"), "con_");
        assert_eq!(safe_name("COM1.mp3", "x"), "COM1.mp3_");
        assert_eq!(safe_name(".hidden.", "x"), "hidden");
        assert_eq!(safe_name(&"a".repeat(300), "x").len(), 100);
    }
}
