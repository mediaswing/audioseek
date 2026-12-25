//! Which file holds each episode, kept in `podcasts.db`, so that an episode
//! already downloaded is recognised whatever its file is called. File names
//! alone can't say: most feeds list only their latest episodes, so a name such
//! as `News (2).mp3` would come to mean a different one as old ones drop off.
//!
//! An episode's file is recorded just before it is downloaded, and it counts as
//! downloaded when that file is there. Files from before there was a record are
//! recognised by their names, once, and recorded.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::Context;
use rusqlite::{Connection, Row, params};

use crate::feed::Episode;
use crate::naming::{self, Namer, Scheme};

/// An episode and the name of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// `None` until it is saved.
    id: Option<i64>,
    pub file_name: String,
    guid: Option<String>,
    url: String,
    title: String,
    /// The date and time the feed gives, as `2024-03-05 14:30:00`.
    published: Option<String>,
}

impl Record {
    fn new(episode: &Episode, file_name: String) -> Self {
        Self {
            id: None,
            file_name,
            guid: episode.guid.clone(),
            url: episode.url.clone(),
            title: episode.title.clone(),
            published: published(episode),
        }
    }

    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            file_name: row.get(1)?,
            guid: row.get(2)?,
            url: row.get(3)?,
            title: row.get(4)?,
            published: row.get(5)?,
        })
    }

    /// How sure it is that this is `episode`, which has the same date and
    /// time: 0 if it isn't. When in doubt it isn't, as downloading an episode
    /// twice is better than never downloading it.
    fn likeness(&self, episode: &Episode) -> u8 {
        let guids_differ = match (&self.guid, &episode.guid) {
            (Some(a), Some(b)) if a == b => return 3,
            (Some(_), Some(_)) => true,
            _ => false,
        };
        // Some feeds make up new guids each time they are read, so a different
        // one doesn't settle it if the date and time say otherwise.
        if episode.date.is_none() && guids_differ {
            return 0;
        }
        if self.url == episode.url {
            return 2;
        }
        // The address may have changed, such as when a podcast moves. Feeds that
        // leave out the time of day are read as giving midnight.
        let has_time = episode.date.is_some_and(|d| d.seconds != 0);
        let date_will_do = episode.date.is_some() && (has_time || !guids_differ);
        let same_path = without_query(&self.url) == without_query(&episode.url);
        u8::from(self.title == episode.title && (date_will_do || same_path))
    }
}

fn published(episode: &Episode) -> Option<String> {
    episode
        .date
        .map(|d| format!("{} {:02}:{:02}:{:02}", d.iso(), d.seconds / 3600, d.seconds / 60 % 60, d.seconds % 60))
}

fn without_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

/// An episode still to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub episode: Episode,
    /// To be saved with [`Records::save`] before it is downloaded.
    pub record: Record,
}

/// What [`Records::sort_out`] found.
#[derive(Debug, Default)]
pub struct Sorted {
    /// Oldest first.
    pub waiting: Vec<Waiting>,
    /// How many episodes are already downloaded.
    pub there: usize,
}

pub struct Records {
    conn: Connection,
}

const COLUMNS: &str = "id, file_name, guid, url, title, published";

impl Records {
    /// On a database set up by [`crate::library::Library`].
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Works out which of a podcast's `episodes` are already in its folder,
    /// `dir`, renaming any not named by `scheme`, and names the rest.
    pub fn sort_out(&self, episodes: &[Episode], dir: &Path, scheme: Scheme) -> anyhow::Result<Sorted> {
        let ordered = naming::oldest_to_newest(episodes);
        let known = self.in_dir(dir)?;
        let mut found = match_up(&known, episodes);
        if known.is_empty() {
            // The folder may have been moved, with its files.
            let moved: Vec<Record> =
                self.in_other_places(dir)?.into_iter().filter(|r| is_complete(&dir.join(&r.file_name))).collect();
            found = match_up(&moved, episodes);
            for record in found.iter_mut().flatten() {
                record.id = None;
            }
        }
        let first_time = known.is_empty() && found.iter().all(Option::is_none);
        let mut claimed: HashSet<String> =
            known.iter().chain(found.iter().flatten()).map(|r| r.file_name.to_lowercase()).collect();
        let guesses = naming::guesses(episodes, &ordered, first_time);
        for ((record, episode), names) in found.iter_mut().zip(episodes).zip(guesses) {
            if record.is_some() {
                continue;
            }
            let name = names.into_iter().find(|n| !claimed.contains(&n.to_lowercase()) && is_complete(&dir.join(n)));
            if let Some(name) = name {
                claimed.insert(name.to_lowercase());
                *record = Some(Record::new(episode, name));
            }
        }
        // Saved in one go, and before any file is renamed.
        let transaction = self.conn.unchecked_transaction()?;
        for (record, episode) in found.iter_mut().zip(episodes) {
            if let Some(record) = record {
                let now = Record { id: record.id, ..Record::new(episode, record.file_name.clone()) };
                if record.id.is_none() || *record != now {
                    *record = now;
                    self.save(record, dir)?;
                }
            }
        }
        transaction.commit().context(NOT_SAVED)?;

        let mut namer = Namer::default();
        claimed.iter().for_each(|name| namer.take(name));
        files_in(dir).iter().for_each(|name| namer.take(name));
        let mut sorted = Sorted::default();
        for index in ordered {
            let episode = &episodes[index];
            let base = scheme.base(episode);
            let Some(mut record) = found[index].take() else {
                let name = format!("{}.{}", namer.name(&base), naming::extension_of(episode));
                sorted.waiting.push(Waiting { episode: episode.clone(), record: Record::new(episode, name) });
                continue;
            };
            let fits = naming::fits(&record.file_name, &base);
            if is_complete(&dir.join(&record.file_name)) {
                if !fits {
                    let new = naming::with_stem(&record.file_name, &namer.name(&base));
                    self.rename(&mut record, dir, new);
                }
                sorted.there += 1;
            } else {
                // Deleted since, or never finished.
                let ext = naming::extension_of(episode);
                let stem = if fits { naming::stem(&record.file_name).to_owned() } else { namer.name(&base) };
                record.file_name = format!("{stem}.{ext}");
                sorted.waiting.push(Waiting { episode: episode.clone(), record });
            }
        }
        Ok(sorted)
    }

    /// Saves which file in `dir` holds an episode.
    pub fn save(&self, record: &mut Record, dir: &Path) -> anyhow::Result<()> {
        let Record { id, file_name, guid, url, title, published } = &*record;
        let folder = dir.file_name().unwrap_or_default().to_string_lossy();
        self.conn
            .prepare_cached(
                "INSERT INTO episodes (id, dir, folder, file_name, guid, url, title, published)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT (id) DO UPDATE SET file_name = ?4, guid = ?5, url = ?6, title = ?7, published = ?8",
            )
            .and_then(|mut s| {
                s.execute(params![id, dir.to_string_lossy(), folder, file_name, guid, url, title, published])
            })
            .context(NOT_SAVED)?;
        if record.id.is_none() {
            record.id = Some(self.conn.last_insert_rowid());
        }
        Ok(())
    }

    /// Renames an episode's file. If it can't be, it keeps the name it has.
    fn rename(&self, record: &mut Record, dir: &Path, new_name: String) {
        let (old, new) = (dir.join(&record.file_name), dir.join(&new_name));
        // Renaming would replace a file already there.
        if new.exists() {
            return;
        }
        if let Err(e) = std::fs::rename(&old, &new) {
            log::warn!("Could not rename {} to {new_name}: {e}", old.display());
            return;
        }
        let old_name = std::mem::replace(&mut record.file_name, new_name);
        if let Err(e) = self.save(record, dir) {
            log::warn!("Could not record that {} was renamed, so it is renamed back: {e:#}", old.display());
            if let Err(e) = std::fs::rename(&new, &old) {
                log::warn!("Could not rename {} back: {e}", new.display());
            }
            record.file_name = old_name;
            return;
        }
        log::info!("Renamed {} to {}", old.display(), record.file_name);
    }

    fn in_dir(&self, dir: &Path) -> anyhow::Result<Vec<Record>> {
        self.select("dir = ?1 ORDER BY id", &[&dir.to_string_lossy()])
    }

    /// The records of folders with the same name in other places, latest first.
    fn in_other_places(&self, dir: &Path) -> anyhow::Result<Vec<Record>> {
        let folder = dir.file_name().unwrap_or_default().to_string_lossy();
        let mut records =
            self.select("folder = ?1 AND dir <> ?2 ORDER BY id DESC", &[&folder, &dir.to_string_lossy()])?;
        let mut seen = HashSet::new();
        records.retain(|r| seen.insert(r.file_name.to_lowercase()));
        Ok(records)
    }

    fn select(&self, which: &str, values: &[&str]) -> anyhow::Result<Vec<Record>> {
        let read = || -> rusqlite::Result<Vec<Record>> {
            let mut statement = self.conn.prepare_cached(&format!("SELECT {COLUMNS} FROM episodes WHERE {which}"))?;
            statement.query_map(rusqlite::params_from_iter(values), Record::read)?.collect()
        };
        read().context("the record of downloaded episodes could not be read")
    }
}

const NOT_SAVED: &str = "the record of downloaded episodes could not be saved";

/// The record of each episode, if it has one, in the order of `episodes`. No
/// record is given to two episodes, and the surest matches are made first.
fn match_up(records: &[Record], episodes: &[Episode]) -> Vec<Option<Record>> {
    let mut by_date: HashMap<Option<&str>, Vec<usize>> = HashMap::new();
    for (index, record) in records.iter().enumerate() {
        by_date.entry(record.published.as_deref()).or_default().push(index);
    }
    let mut pairs = Vec::new();
    for (index, episode) in episodes.iter().enumerate() {
        for &record in by_date.get(&published(episode).as_deref()).into_iter().flatten() {
            let likeness = records[record].likeness(episode);
            if likeness > 0 {
                pairs.push((likeness, record, index));
            }
        }
    }
    pairs.sort_by_key(|&(likeness, ..)| std::cmp::Reverse(likeness));
    let mut used = HashSet::new();
    let mut found = vec![None; episodes.len()];
    for (_, record, index) in pairs {
        if found[index].is_none() && used.insert(record) {
            found[index] = Some(records[record].clone());
        }
    }
    found
}

/// The names in `dir` that are in use. An empty file isn't a download, so its
/// name can be used.
fn files_in(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.metadata().map_or(true, |m| !m.is_file() || m.len() > 0))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Whether a finished download is already at `path`.
fn is_complete(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::feed::PubDate;
    use crate::library::Library;

    /// Its address and guid are made from its date and time.
    fn episode(title: &str, day: u8, hour: u32) -> Episode {
        Episode {
            title: title.into(),
            url: format!("https://e.com/{day}-{hour}.mp3"),
            guid: Some(format!("{day}-{hour}")),
            mime: None,
            date: Some(PubDate { year: 2024, month: 3, day, seconds: hour * 3600 }),
            length: None,
        }
    }

    fn undated(title: &str, id: &str) -> Episode {
        Episode { url: format!("https://e.com/{id}.mp3"), guid: Some(id.into()), date: None, ..episode(title, 1, 0) }
    }

    fn records() -> Records {
        Library::in_memory().unwrap().records().unwrap()
    }

    /// Downloads what is waiting, writing each episode's address in its file.
    /// Returns the addresses downloaded.
    fn run(records: &Records, dir: &Path, episodes: &[Episode], scheme: Scheme) -> Vec<String> {
        let sorted = records.sort_out(episodes, dir, scheme).unwrap();
        assert_eq!(sorted.there + sorted.waiting.len(), episodes.len());
        let download = |mut w: Waiting| {
            records.save(&mut w.record, dir).unwrap();
            let path = dir.join(&w.record.file_name);
            assert!(!is_complete(&path), "{} would be replaced", path.display());
            std::fs::write(path, &w.episode.url).unwrap();
            w.episode.url
        };
        sorted.waiting.into_iter().map(download).collect()
    }

    /// Each file's name and contents.
    fn files(dir: &Path) -> BTreeMap<String, String> {
        let read = |name: String| (name.clone(), std::fs::read_to_string(dir.join(name)).unwrap());
        files_in(dir).into_iter().map(read).collect()
    }

    fn write(dir: &Path, files: &[(&str, &str)]) {
        for (name, contents) in files {
            std::fs::write(dir.join(name), contents).unwrap();
        }
    }

    #[test]
    fn new_episodes_are_downloaded_as_old_ones_drop_off_the_feed() {
        // By day, by hour, and at the same minute; newest first.
        let feeds = [
            [episode("News", 7, 0), episode("News", 6, 0), episode("News", 5, 0)],
            [episode("News", 5, 10), episode("News", 5, 9), episode("News", 5, 8)],
            ["c", "b", "a"].map(|id| Episode {
                guid: Some(id.into()),
                url: format!("https://e.com/{id}.mp3"),
                ..episode("News", 5, 0)
            }),
        ];
        for all in &feeds {
            for scheme in Scheme::ALL {
                for listed in [1, 2] {
                    let (dir, records) = (tempfile::tempdir().unwrap(), records());
                    for latest in (0..=all.len() - listed).rev() {
                        run(&records, dir.path(), &all[latest..latest + listed], scheme);
                        let again = run(&records, dir.path(), &all[latest..latest + listed], scheme);
                        assert!(again.is_empty(), "{scheme:?}: {again:?} twice");
                    }
                    let mut have: Vec<String> = files(dir.path()).into_values().collect();
                    let mut want: Vec<String> = all.iter().map(|e| e.url.clone()).collect();
                    have.sort();
                    want.sort();
                    assert_eq!(have, want, "{scheme:?}, {listed} listed");
                }
            }
        }
    }

    #[test]
    fn a_dated_episode_isnt_taken_for_an_undated_one_with_the_same_title() {
        for scheme in Scheme::ALL {
            let (dir, records) = (tempfile::tempdir().unwrap(), records());
            run(&records, dir.path(), &[undated("News", "x")], scheme);
            let got = run(&records, dir.path(), &[episode("News", 6, 0), undated("News", "x")], scheme);
            assert_eq!(got, ["https://e.com/6-0.mp3"], "{scheme:?}");
        }
    }

    #[test]
    fn changing_the_scheme_renames_the_right_files() {
        let (dir, records) = (tempfile::tempdir().unwrap(), records());
        run(&records, dir.path(), &[episode("News", 6, 0), episode("News", 5, 0)], Scheme::Title);
        // The oldest has dropped off, so its file is left as it is.
        let now = [episode("News", 7, 0), episode("News", 6, 0)];
        for scheme in [Scheme::DateTime, Scheme::DateTitle, Scheme::Title, Scheme::DateTime] {
            run(&records, dir.path(), &now, scheme);
        }
        let want = [
            ("06-03-24-00-00.mp3", "https://e.com/6-0.mp3"),
            ("07-03-24-00-00.mp3", "https://e.com/7-0.mp3"),
            ("News.mp3", "https://e.com/5-0.mp3"),
        ];
        assert_eq!(files(dir.path()), want.map(|(a, b)| (a.to_owned(), b.to_owned())).into());
    }

    #[test]
    fn files_from_before_there_was_a_record_are_recognised() {
        // As version 1.0.0 named them, and as early versions did.
        let (dir, records) = (tempfile::tempdir().unwrap(), records());
        write(dir.path(), &[("05-03-24-08-00.mp3", "a"), ("2024-03-05 (2).mp3", "b"), ("2024-03-05 (3).mp3", "")]);
        let episodes = [episode("C", 5, 20), episode("B", 5, 14), episode("A", 5, 8)];
        assert_eq!(run(&records, dir.path(), &episodes, Scheme::Title), ["https://e.com/5-20.mp3"]);
        let have = files(dir.path());
        assert_eq!((have["A.mp3"].as_str(), have["B.mp3"].as_str()), ("a", "b"));

        // Without the record, such as on a new computer, titles will do.
        assert!(run(&self::records(), dir.path(), &episodes, Scheme::Title).is_empty());
    }

    #[test]
    fn a_file_that_isnt_an_episodes_is_never_replaced() {
        let (dir, records) = (tempfile::tempdir().unwrap(), records());
        run(&records, dir.path(), &[episode("A", 5, 8)], Scheme::DateTime);
        write(dir.path(), &[("A.mp3", "mine"), ("b.mp3", "mine")]);
        run(&records, dir.path(), &[episode("B", 6, 8), episode("A", 5, 8)], Scheme::Title);
        let have = files(dir.path());
        assert_eq!((have["A.mp3"].as_str(), have["b.mp3"].as_str()), ("mine", "mine"));
        assert_eq!(have["A (2).mp3"], "https://e.com/5-8.mp3");
        assert_eq!(have["B (2).mp3"], "https://e.com/6-8.mp3");
    }

    #[test]
    fn a_deleted_file_is_downloaded_again() {
        let (dir, records) = (tempfile::tempdir().unwrap(), records());
        let episodes = [episode("B", 6, 8), episode("A", 5, 8)];
        run(&records, dir.path(), &episodes, Scheme::Title);
        std::fs::remove_file(dir.path().join("A.mp3")).unwrap();
        assert_eq!(run(&records, dir.path(), &episodes, Scheme::Title), ["https://e.com/5-8.mp3"]);
        assert_eq!(files(dir.path()).into_keys().collect::<Vec<_>>(), ["A.mp3", "B.mp3"]);
    }

    #[test]
    fn a_new_title_or_address_isnt_a_new_episode() {
        let (dir, records) = (tempfile::tempdir().unwrap(), records());
        run(&records, dir.path(), &[episode("Pilot", 5, 8)], Scheme::Title);
        let retitled = Episode { url: "https://new.com/1.mp3".into(), ..episode("The Pilot", 5, 8) };
        assert!(run(&records, dir.path(), std::slice::from_ref(&retitled), Scheme::Title).is_empty());
        assert_eq!(files(dir.path()).into_keys().collect::<Vec<_>>(), ["The Pilot.mp3"], "it follows the title");
        let moved = Episode { url: "https://newer.com/1.mp3".into(), guid: Some("new".into()), ..retitled };
        assert!(run(&records, dir.path(), &[moved], Scheme::Title).is_empty());
    }

    #[test]
    fn a_folder_moved_with_its_files_is_recognised() {
        let (place, records) = (tempfile::tempdir().unwrap(), records());
        let (old, new) = (place.path().join("old").join("Show"), place.path().join("new").join("Show"));
        std::fs::create_dir_all(&old).unwrap();
        run(&records, &old, &[episode("News", 6, 0), episode("News", 5, 0)], Scheme::Title);
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::rename(&old, &new).unwrap();
        let got = run(&records, &new, &[episode("News", 7, 0), episode("News", 6, 0)], Scheme::Title);
        assert_eq!(got, ["https://e.com/7-0.mp3"]);

        // An empty folder in a third place starts afresh.
        let empty = place.path().join("empty").join("Show");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(run(&records, &empty, &[episode("News", 7, 0)], Scheme::Title).len(), 1);
    }
}
