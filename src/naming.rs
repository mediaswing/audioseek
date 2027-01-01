//! What each episode's file is called, by the [`Scheme`] chosen on the Settings
//! tab. By default that is its publication date and time, as
//! `05-03-24-14-30.mp3` (see [`crate::feed::PubDate::file_stem`]). A second
//! episode that would have the same name gets `(2)`, and so on. Which file is
//! which episode's is kept in [`crate::records`].
//!
//! Before that record was kept, a file's name was all there was to go by, and
//! [`guesses`] has the names an episode's file may have from then. Early,
//! unreleased versions named files by date alone, as `2024-03-05.mp3`, with
//! `(2)` for a second episode on the same day.

use std::collections::{HashMap, HashSet};

use crate::feed::Episode;
use crate::i18n::t;

/// How episodes' files are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    /// `05-03-24-14-30`
    DateTime,
    /// `2024-03-05 - Title`, which sorts by date.
    DateTitle,
    /// `Title`
    Title,
}

impl Scheme {
    pub const ALL: [Scheme; 3] = [Scheme::DateTime, Scheme::DateTitle, Scheme::Title];

    /// Its name in `settings.json`.
    pub fn key(self) -> &'static str {
        match self {
            Scheme::DateTime => "date-time",
            Scheme::DateTitle => "date-title",
            Scheme::Title => "title",
        }
    }

    /// Its name and an example, for the Settings tab.
    pub fn description(self) -> String {
        match self {
            Scheme::DateTime => t!("naming-date-time"),
            Scheme::DateTitle => t!("naming-date-title"),
            Scheme::Title => t!("naming-title"),
        }
    }

    /// The episode's name before any number or extension. Not translated, as
    /// changing the language would then rename files.
    pub fn base(self, episode: &Episode) -> String {
        let title = safe_name(&episode.title, "Episode");
        match (self, episode.date) {
            (Scheme::Title, _) => title,
            (_, None) => format!("Undated - {title}"),
            (Scheme::DateTime, Some(date)) => date.file_stem(),
            (Scheme::DateTitle, Some(date)) => format!("{} - {title}", date.iso()),
        }
    }
}

/// Gives out names that aren't in use. Names differing only in capitals or
/// extension count as the same.
#[derive(Default)]
pub struct Namer {
    /// The names in use, and the last number tried for each, in lower case.
    taken: HashSet<String>,
    numbers: HashMap<String, usize>,
}

impl Namer {
    /// Marks a file's name as in use.
    pub fn take(&mut self, file_name: &str) {
        self.taken.insert(stem(file_name).to_lowercase());
    }

    /// `base`, with a number if it is in use, without an extension. A number is
    /// passed over if a title that ends in it, such as "Part (2)", has it.
    pub fn name(&mut self, base: &str) -> String {
        let number = self.numbers.entry(base.to_lowercase()).or_default();
        loop {
            *number += 1;
            let stem = if *number == 1 { base.to_owned() } else { format!("{base} ({number})") };
            if self.taken.insert(stem.to_lowercase()) {
                return stem;
            }
        }
    }
}

/// A file's name without its extension.
pub fn stem(file_name: &str) -> &str {
    file_name.rsplit_once('.').map_or(file_name, |(stem, _)| stem)
}

/// `file_name` with another stem but the same extension.
pub fn with_stem(file_name: &str, stem: &str) -> String {
    file_name.rsplit_once('.').map_or_else(|| stem.to_owned(), |(_, ext)| format!("{stem}.{ext}"))
}

/// Whether a file is already named `base`, with or without a number.
pub fn fits(file_name: &str, base: &str) -> bool {
    let (stem, base) = (stem(file_name).to_lowercase(), base.to_lowercase());
    let numbered = || {
        let number = stem.strip_prefix(&base)?.strip_prefix(" (")?.strip_suffix(')')?;
        Some(!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
    };
    stem == base || numbered().unwrap_or(false)
}

/// The places of `episodes`, from the oldest to the newest. Undated ones go last.
pub fn oldest_to_newest(episodes: &[Episode]) -> Vec<usize> {
    // Most feeds list the newest first, so among episodes with the same date
    // and time, the later one in the feed is the older.
    let mut ordered: Vec<usize> = (0..episodes.len()).collect();
    if !oldest_first(episodes) {
        ordered.reverse();
    }
    ordered.sort_by_key(|&i| (episodes[i].date.is_none(), episodes[i].date));
    ordered
}

/// The names a file may have that isn't in the record, for each of `episodes`,
/// likeliest first. `first_time` is whether nothing in the folder is in it.
///
/// Numbers depend on which episodes the feed lists, so once there is a record
/// only names without one are trusted. Titles aren't trusted then at all, nor
/// ever if they are repeated, as another episode may have had the same one.
pub fn guesses(episodes: &[Episode], ordered: &[usize], first_time: bool) -> Vec<Vec<String>> {
    let by_date = names(episodes, ordered, Scheme::DateTime);
    if !first_time {
        let trusted = |(name, episode): (String, &Episode)| {
            let plain = episode.date.is_some() && stem(&name) == Scheme::DateTime.base(episode);
            if plain { vec![name] } else { Vec::new() }
        };
        return by_date.into_iter().zip(episodes).map(trusted).collect();
    }
    let mut guesses: Vec<Vec<String>> = by_date.into_iter().map(|name| vec![name]).collect();
    for (names, old) in guesses.iter_mut().zip(old_names(episodes)) {
        names.extend(old);
    }
    for scheme in [Scheme::DateTitle, Scheme::Title] {
        let mut uses: HashMap<String, usize> = HashMap::new();
        for episode in episodes {
            *uses.entry(scheme.base(episode).to_lowercase()).or_default() += 1;
        }
        for (names, episode) in guesses.iter_mut().zip(episodes) {
            let base = scheme.base(episode);
            if uses[&base.to_lowercase()] == 1 {
                names.push(format!("{base}.{}", extension_of(episode)));
            }
        }
    }
    // A name that two episodes could have had is neither's.
    let mut owners: HashMap<String, HashSet<usize>> = HashMap::new();
    for (index, names) in guesses.iter().enumerate() {
        for name in names {
            owners.entry(name.to_lowercase()).or_default().insert(index);
        }
    }
    for names in &mut guesses {
        names.retain(|name| owners[&name.to_lowercase()].len() == 1);
    }
    guesses
}

/// The name `scheme` gives each episode in an empty folder, in the order of
/// `episodes`. Numbers are given out in the order of `ordered`.
fn names(episodes: &[Episode], ordered: &[usize], scheme: Scheme) -> Vec<String> {
    let mut namer = Namer::default();
    let mut names = vec![String::new(); episodes.len()];
    for &index in ordered {
        let episode = &episodes[index];
        names[index] = format!("{}.{}", namer.name(&scheme.base(episode)), extension_of(episode));
    }
    names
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
        names[index] = Some(format!("{stem}.{}", extension_of(episode)));
    }
    names
}

/// The extension of an episode's file; see [`extension`].
pub fn extension_of(episode: &Episode) -> String {
    extension(&episode.url, episode.mime.as_deref())
}

/// The extensions an episode's file can have. Any other on the end of its address
/// isn't used: a feed mustn't be able to put a program in the folder, and `.part`
/// is for downloads that aren't finished.
const EXTENSIONS: [&str; 31] = [
    "mp3", "m4a", "m4b", "mp4", "m4v", "aac", "ogg", "oga", "ogv", "opus", "flac", "wav", "wma", "wmv", "webm", "weba",
    "mov", "mkv", "mka", "avi", "aif", "aiff", "mp2", "mpg", "mpeg", "mpga", "3gp", "amr", "caf", "pdf", "epub",
];

/// The file's extension: the one on the end of its address if it is in
/// [`EXTENSIONS`], or else the one its type calls for, or else `mp3`, as most
/// podcasts are.
pub fn extension(url: &str, mime: Option<&str>) -> String {
    let from_url = url::Url::parse(url).ok().and_then(|u| {
        let last = u.path_segments()?.next_back()?.to_owned();
        let (_, ext) = last.rsplit_once('.')?;
        let ext = ext.to_ascii_lowercase();
        EXTENSIONS.contains(&ext.as_str()).then_some(ext)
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
            guid: None,
            length: None,
        }
    }

    /// Each episode's title and file name, oldest first.
    fn plan(episodes: &[Episode], scheme: Scheme) -> Vec<(String, String)> {
        let ordered = oldest_to_newest(episodes);
        let names = names(episodes, &ordered, scheme);
        ordered.into_iter().map(|i| (episodes[i].title.clone(), names[i].clone())).collect()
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
        let planned = plan(&episodes, Scheme::DateTime);
        let names: Vec<&str> = planned.iter().map(|p| p.1.as_str()).collect();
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
        let ordered = oldest_to_newest(&episodes);
        let all = guesses(&episodes, &ordered, true);
        let others: Vec<Vec<&str>> =
            ordered.iter().map(|&i| all[i][1..].iter().map(String::as_str).collect()).collect();
        assert_eq!(
            others,
            [
                vec!["2024-03-04.mp3", "2024-03-04 - Yesterday.mp3", "Yesterday.mp3"],
                vec!["2024-03-05.m4a", "2024-03-05 - Morning.m4a", "Morning.m4a"],
                vec!["2024-03-05 (2).mp3", "2024-03-05 - Evening.mp3", "Evening.mp3"],
                vec!["2024-03-05 (3).mp3", "2024-03-05 - Evening, a second later.mp3", "Evening, a second later.mp3"],
                vec![],
                vec![]
            ]
        );
    }

    #[test]
    fn names_files_by_title() {
        // Newest first, as feeds have them.
        let episodes = [
            episode("News", "https://e.com/c.mp3", Some((5, 0))),
            episode("news", "https://e.com/b.mp3", Some((4, 0))),
            episode("", "https://e.com/a.mp3", None),
        ];
        let names = |scheme| -> Vec<String> { plan(&episodes, scheme).into_iter().map(|p| p.1).collect() };
        assert_eq!(names(Scheme::Title), ["news.mp3", "News (2).mp3", "Episode.mp3"]);
        assert_eq!(
            names(Scheme::DateTitle),
            ["2024-03-04 - news.mp3", "2024-03-05 - News.mp3", "Undated - Episode.mp3"]
        );
    }

    #[test]
    fn a_name_two_episodes_could_have_had_is_neithers() {
        // The second's title is the first's name by date and time.
        let episodes = [
            episode("05-03-24-00-00", "https://e.com/b.mp3", Some((6, 0))),
            episode("A", "https://e.com/a.mp3", Some((5, 0))),
        ];
        for names in guesses(&episodes, &oldest_to_newest(&episodes), true) {
            assert!(!names.contains(&"05-03-24-00-00.mp3".to_owned()), "{names:?}");
        }
    }

    #[test]
    fn knows_a_name_with_a_number() {
        assert!(fits("News.mp3", "news") && fits("News (12).mp3", "News") && fits("Part (2).mp3", "Part (2)"));
        assert!(!fits("News ().mp3", "News") && !fits("News (a).mp3", "News") && !fits("Newsnight.mp3", "News"));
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
        let before = plan(&old, Scheme::DateTime);
        let after = plan(&new, Scheme::DateTime);
        assert_eq!(after[..2], before[..]);
        assert_eq!(after[2].1, "05-03-24-00-00 (3).mp3");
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
        let names = |episodes: &[Episode]| -> Vec<(String, String)> { plan(episodes, Scheme::DateTime) };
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
            plan(&episodes, Scheme::DateTime).into_iter().map(|p| p.1).collect()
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
        // Never a program, nor what unfinished downloads end in.
        for ending in ["exe", "lnk", "part", "sh"] {
            assert_eq!(extension(&format!("https://e.com/show.{ending}"), Some("audio/mpeg")), "mp3");
        }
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
