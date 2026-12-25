//! What each episode's file is called: its publication date and time, as
//! `05-03-24-14-30.mp3` (see [`crate::feed::PubDate::file_stem`]). A second
//! episode at the same minute is `05-03-24-14-30 (2).mp3`, and so on, counting
//! from the earliest, so the names stay the same when new episodes come out and
//! episodes already downloaded are recognised.
//!
//! Early, unreleased versions named files by date alone, as `2024-03-05.mp3`, with
//! `(2)` for a second episode on the same day. Each episode keeps the name it
//! would have had then, so that a file under it can be renamed.

use std::collections::{HashMap, HashSet};

use crate::feed::Episode;

/// An episode with the name its file will have, extension included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub episode: Episode,
    pub file_name: String,
    /// The name an early, unreleased version gave it, if different.
    pub old_name: Option<String>,
}

/// Names the episodes of one podcast, oldest first. Undated episodes go last,
/// named after their titles, as there is no date to name them by.
pub fn plan(episodes: &[Episode]) -> Vec<Planned> {
    let mut old_names = old_names(episodes);
    // Most feeds list the newest first, so among episodes with the same date
    // and time, the later one in the feed is the older.
    let mut ordered: Vec<usize> = (0..episodes.len()).collect();
    if !oldest_first(episodes) {
        ordered.reverse();
    }
    ordered.sort_by_key(|&i| (episodes[i].date.is_none(), episodes[i].date));
    // The names given so far, and the last number tried for each, in lower case.
    let mut taken: HashSet<String> = HashSet::new();
    let mut numbers: HashMap<String, usize> = HashMap::new();
    ordered
        .into_iter()
        .map(|index| {
            let episode = &episodes[index];
            let ext = extension(&episode.url, episode.mime.as_deref());
            let base = match episode.date {
                Some(date) => date.file_stem(),
                None => format!("Undated - {}", safe_name(&episode.title, "Episode")),
            };
            // Two episodes at the same minute, or undated ones with the same
            // title, still need two files. A number is passed over if a title
            // that ends in it, such as "Part (2)", has already taken the name.
            let number = numbers.entry(base.to_lowercase()).or_default();
            let stem = loop {
                *number += 1;
                let stem = if *number == 1 { base.clone() } else { format!("{base} ({number})") };
                if taken.insert(stem.to_lowercase()) {
                    break stem;
                }
            };
            Planned { episode: episode.clone(), file_name: format!("{stem}.{ext}"), old_name: old_names[index].take() }
        })
        .collect()
}

/// Whether a feed lists its oldest episode first, going by whether its dates
/// mostly rise or fall. Without dates to go by, it is taken not to.
fn oldest_first(episodes: &[Episode]) -> bool {
    let dates: Vec<_> = episodes.iter().filter_map(|e| e.date).collect();
    let rises = dates.windows(2).filter(|pair| pair[0] < pair[1]).count();
    let falls = dates.windows(2).filter(|pair| pair[0] > pair[1]).count();
    rises > falls
}

/// The name an early version gave each episode, in the order of `episodes`.
/// Those versions took every feed to list its newest episode first.
fn old_names(episodes: &[Episode]) -> Vec<Option<String>> {
    let mut ordered: Vec<usize> = (0..episodes.len()).rev().collect();
    ordered.sort_by_key(|&i| episodes[i].date);
    let mut per_day: HashMap<String, usize> = HashMap::new();
    let mut names = vec![None; episodes.len()];
    for index in ordered {
        let episode = &episodes[index];
        let Some(date) = episode.date else { continue };
        let day = date.iso();
        let count = per_day.entry(day.clone()).or_default();
        *count += 1;
        let stem = if *count == 1 { day } else { format!("{day} ({count})") };
        names[index] = Some(format!("{stem}.{}", extension(&episode.url, episode.mime.as_deref())));
    }
    names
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

/// The most bytes in a name from [`safe_name`]. Linux allows 255 in a file's
/// name, and this leaves room for "Undated - ", a number and the extension.
const MAX_NAME_BYTES: usize = 200;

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
    // Most characters outside English take two to four bytes each.
    while name.len() > MAX_NAME_BYTES {
        name.pop();
    }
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
    let stem_end = name.find('.').unwrap_or(name.len());
    let stem = name[..stem_end].trim_end().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        // Before any dot, as Windows looks only at what comes before the first.
        name.insert(stem_end, '_');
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
    fn a_feed_that_lists_the_oldest_first_keeps_its_names() {
        let old = [
            episode("First", "https://e.com/1.mp3", Some((4, 0))),
            episode("A", "https://e.com/a.mp3", Some((5, 0))),
            episode("B", "https://e.com/b.mp3", Some((5, 0))),
        ];
        let mut new = old.to_vec();
        new.push(episode("C", "https://e.com/c.mp3", Some((5, 0))));
        let names = |episodes: &[Episode]| -> Vec<(String, String)> {
            plan(episodes).into_iter().map(|p| (p.episode.title, p.file_name)).collect()
        };
        let after = names(&new);
        assert_eq!(after[..3], names(&old)[..]);
        assert_eq!(after[1], ("A".into(), "05-03-24-00-00.mp3".into()));
        assert_eq!(after[3], ("C".into(), "05-03-24-00-00 (3).mp3".into()));
    }

    #[test]
    fn a_title_ending_in_a_number_never_shares_a_file() {
        let names = |titles: &[&str]| -> Vec<String> {
            // Newest first, as feeds have them.
            let episodes: Vec<Episode> =
                titles.iter().rev().map(|title| episode(title, "https://e.com/a.mp3", None)).collect();
            plan(&episodes).into_iter().map(|p| p.file_name).collect()
        };
        assert_eq!(
            names(&["Part", "Part", "Part (2)"]),
            ["Undated - Part.mp3", "Undated - Part (2).mp3", "Undated - Part (2) (2).mp3"]
        );
        assert_eq!(
            names(&["Part", "Part (2)", "part"]),
            ["Undated - Part.mp3", "Undated - Part (2).mp3", "Undated - part (3).mp3"]
        );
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
        assert_eq!(safe_name("COM1.mp3", "x"), "COM1_.mp3");
        assert_eq!(safe_name("Con .fm", "x"), "Con _.fm");
        assert_eq!(safe_name("Conference", "x"), "Conference");
        assert_eq!(safe_name(".hidden.", "x"), "hidden");
        assert_eq!(safe_name(&"a".repeat(300), "x").len(), 100);
        assert_eq!(safe_name(&"日".repeat(120), "x"), "日".repeat(66), "within Linux's limit in bytes");
    }
}
