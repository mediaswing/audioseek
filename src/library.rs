//! The podcasts the app knows about, kept in `podcasts.db`, an SQLite database
//! in the app's data folder. Opening an OPML file adds the podcasts in it that
//! aren't there already. Each can be ticked or unticked for downloading, or
//! removed, which leaves its episodes where they are.
//!
//! Each podcast's folder is named when it is added, and keeps that name, so it
//! doesn't change when other podcasts are unticked or removed.
//!
//! The same database has the record of which file holds each episode; see
//! [`crate::records`].

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use rusqlite::{Connection, OptionalExtension, params};

use crate::feed::{self, PubDate};
use crate::i18n::t;
use crate::naming;
use crate::opml::Podcast;
use crate::records::Records;

/// The database's file, in [`crate::settings::data_dir`].
pub const DATABASE_FILE: &str = "podcasts.db";

/// The layout of the database this version makes, in SQLite's `user_version`.
const SCHEMA_VERSION: i64 = 3;

/// Added in version 3: the date, as `2024-03-05`, that a podcast's episodes are
/// downloaded from.
const SINCE_COLUMN: &str = "ALTER TABLE podcasts ADD COLUMN since TEXT;
     PRAGMA user_version = 3;";

/// Added in version 2. `dir` is the podcast's folder and `folder` its last part.
const EPISODES_TABLE: &str = "CREATE TABLE IF NOT EXISTS episodes (
         id INTEGER PRIMARY KEY,
         dir TEXT NOT NULL,
         folder TEXT NOT NULL,
         file_name TEXT NOT NULL,
         guid TEXT,
         url TEXT NOT NULL,
         title TEXT NOT NULL,
         published TEXT
     );
     CREATE INDEX IF NOT EXISTS episodes_dir ON episodes (dir);
     CREATE INDEX IF NOT EXISTS episodes_folder ON episodes (folder);
     PRAGMA user_version = 2;";

/// A podcast in the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub id: i64,
    pub title: String,
    pub feed_url: String,
    /// The folder its episodes go in, inside the download folder.
    pub folder: String,
    /// Ticked, to be downloaded by Download All.
    pub selected: bool,
    /// Download All leaves out episodes published before this date, if there is one.
    pub since: Option<PubDate>,
}

/// What the record of downloaded episodes says about a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    pub id: i64,
    pub title: String,
    /// The date and time the feed gives, as `2024-03-05 14:30:00`.
    pub published: Option<String>,
}

/// What [`Library::add`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Added {
    /// Podcasts that weren't in the database before.
    pub new: usize,
    /// Podcasts in the OPML file, new or not.
    pub listed: usize,
}

pub struct Library {
    conn: Connection,
    /// Where it is kept, or nowhere, for the tests or when the file can't be opened.
    path: Option<PathBuf>,
    /// Made just now, rather than kept from before.
    new: bool,
}

impl Library {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| t!("error-path-not-made", path = dir.display().to_string()))?;
        }
        let conn =
            Connection::open(path).with_context(|| t!("error-path-not-opened", path = path.display().to_string()))?;
        Self::set_up(conn, Some(path.to_owned()))
            .with_context(|| t!("error-path-not-used", path = path.display().to_string()))
    }

    /// A database that is gone when the app closes.
    pub fn in_memory() -> anyhow::Result<Self> {
        Self::set_up(Connection::open_in_memory()?, None)
    }

    fn set_up(conn: Connection, path: Option<PathBuf>) -> anyhow::Result<Self> {
        // In case the app is open twice and both write at once.
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let new = version == 0;
        match version {
            0 => conn.execute_batch(&format!(
                "BEGIN;
                 CREATE TABLE IF NOT EXISTS podcasts (
                     id INTEGER PRIMARY KEY,
                     title TEXT NOT NULL,
                     feed_url TEXT NOT NULL UNIQUE,
                     folder TEXT NOT NULL,
                     selected INTEGER NOT NULL DEFAULT 1
                 );
                 {EPISODES_TABLE}
                 {SINCE_COLUMN}
                 COMMIT;"
            ))?,
            1 => conn.execute_batch(&format!("BEGIN; {EPISODES_TABLE} {SINCE_COLUMN} COMMIT;"))?,
            2 => conn.execute_batch(&format!("BEGIN; {SINCE_COLUMN} COMMIT;"))?,
            SCHEMA_VERSION => {}
            _ => bail!(t!("error-newer-library")),
        }
        Ok(Self { conn, path, new })
    }

    /// The record of downloaded episodes, on a connection of its own for the
    /// thread that downloads.
    pub fn records(&self) -> anyhow::Result<Records> {
        let library = match &self.path {
            Some(path) => Self::open(path)?,
            None => Self::in_memory()?,
        };
        Ok(Records::new(library.conn))
    }

    /// The episodes recorded as being in `dir`, a podcast's folder, by the names
    /// of their files. The files may not be there.
    pub fn recorded_in(&self, dir: &Path) -> anyhow::Result<HashMap<String, Recorded>> {
        let mut statement =
            self.conn.prepare_cached("SELECT file_name, id, title, published FROM episodes WHERE dir = ?1")?;
        let rows = statement.query_map([dir.to_string_lossy()], |row| {
            Ok((row.get(0)?, Recorded { id: row.get(1)?, title: row.get(2)?, published: row.get(3)? }))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Where the file of the episode recorded as `id` is now, as downloading can
    /// rename it.
    pub fn file_of(&self, id: i64) -> anyhow::Result<Option<PathBuf>> {
        let mut statement = self.conn.prepare_cached("SELECT dir, file_name FROM episodes WHERE id = ?1")?;
        let found =
            statement.query_row([id], |row| Ok(PathBuf::from(row.get::<_, String>(0)?).join(row.get::<_, String>(1)?)));
        Ok(found.optional()?)
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Whether the database was made when it was opened, so this is the first
    /// time the app has used it.
    pub fn is_new(&self) -> bool {
        self.new
    }

    /// Every podcast, in the order they were added.
    pub fn podcasts(&self) -> anyhow::Result<Vec<Saved>> {
        let mut statement = self
            .conn
            .prepare_cached("SELECT id, title, feed_url, folder, selected, since FROM podcasts ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok(Saved {
                id: row.get(0)?,
                title: row.get(1)?,
                feed_url: row.get(2)?,
                folder: row.get(3)?,
                selected: row.get(4)?,
                since: row.get::<_, Option<String>>(5)?.as_deref().and_then(feed::parse_date),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Adds the podcasts not in the database yet, ticked, each with a folder no
    /// other podcast has. One already there keeps its folder and whether it is
    /// ticked, but takes the title the OPML file gives it now.
    pub fn add(&mut self, podcasts: &[Podcast]) -> anyhow::Result<Added> {
        let transaction = self.conn.transaction()?;
        let mut taken: HashSet<String> = {
            let mut statement = transaction.prepare("SELECT folder FROM podcasts")?;
            let folders = statement.query_map([], |row| row.get::<_, String>(0))?;
            folders.map(|f| f.map(|f| f.to_lowercase())).collect::<Result<_, _>>()?
        };
        let mut new = 0;
        for podcast in podcasts {
            let existing: Option<i64> = transaction
                .query_row("SELECT id FROM podcasts WHERE feed_url = ?1", [&podcast.feed_url], |row| row.get(0))
                .optional()?;
            match existing {
                Some(id) => {
                    transaction.execute("UPDATE podcasts SET title = ?1 WHERE id = ?2", params![podcast.title, id])?;
                }
                None => {
                    let folder = naming::folder_name(&podcast.title, &taken);
                    taken.insert(folder.to_lowercase());
                    transaction.execute(
                        "INSERT INTO podcasts (title, feed_url, folder, selected) VALUES (?1, ?2, ?3, 1)",
                        params![podcast.title, podcast.feed_url, folder],
                    )?;
                    new += 1;
                }
            }
        }
        transaction.commit()?;
        Ok(Added { new, listed: podcasts.len() })
    }

    pub fn set_selected(&self, id: i64, selected: bool) -> anyhow::Result<()> {
        self.conn.execute("UPDATE podcasts SET selected = ?1 WHERE id = ?2", params![selected, id])?;
        Ok(())
    }

    pub fn set_since(&self, id: i64, since: Option<PubDate>) -> anyhow::Result<()> {
        self.conn.execute("UPDATE podcasts SET since = ?1 WHERE id = ?2", params![since.map(PubDate::iso), id])?;
        Ok(())
    }

    pub fn remove(&self, id: i64) -> anyhow::Result<()> {
        self.conn.execute("DELETE FROM podcasts WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn podcast(title: &str, feed_url: &str) -> Podcast {
        Podcast { title: title.into(), feed_url: feed_url.into() }
    }

    #[test]
    fn adds_each_feed_once_and_keeps_what_is_ticked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join(DATABASE_FILE);
        let mut library = Library::open(&path).unwrap();
        assert!(library.is_new());
        let added = library.add(&[podcast("News", "https://e.com/a"), podcast("Sport", "https://e.com/b")]).unwrap();
        assert_eq!(added, Added { new: 2, listed: 2 });
        let first = library.podcasts().unwrap();
        library.set_selected(first[0].id, false).unwrap();
        let since = feed::parse_date("2024-03-05");
        library.set_since(first[0].id, since).unwrap();
        drop(library);

        // Opened again, as when the app starts, then given a newer OPML file.
        let mut library = Library::open(&path).unwrap();
        assert!(!library.is_new());
        let added =
            library.add(&[podcast("News Daily", "https://e.com/a"), podcast("Film", "https://e.com/c")]).unwrap();
        assert_eq!(added, Added { new: 1, listed: 2 });
        let saved = library.podcasts().unwrap();
        assert_eq!([saved[0].since, saved[1].since], [since, None]);
        library.set_since(saved[0].id, None).unwrap();
        assert_eq!(library.podcasts().unwrap()[0].since, None);
        let summary: Vec<(&str, &str, bool)> =
            saved.iter().map(|p| (p.title.as_str(), p.folder.as_str(), p.selected)).collect();
        assert_eq!(summary, [("News Daily", "News", false), ("Sport", "Sport", true), ("Film", "Film", true)]);
    }

    #[test]
    fn folders_stay_the_same_and_are_never_shared() {
        let mut library = Library::in_memory().unwrap();
        library.add(&[podcast("Show", "https://e.com/1"), podcast("show", "https://e.com/2")]).unwrap();
        let saved = library.podcasts().unwrap();
        assert_eq!(saved.iter().map(|p| p.folder.as_str()).collect::<Vec<_>>(), ["Show", "show (2)"]);

        // Removing the first leaves the second in its folder, and one added
        // later with the same title gets the folder that is free again.
        library.remove(saved[0].id).unwrap();
        library.add(&[podcast("Show", "https://e.com/3")]).unwrap();
        let saved = library.podcasts().unwrap();
        let summary: Vec<(&str, &str)> = saved.iter().map(|p| (p.feed_url.as_str(), p.folder.as_str())).collect();
        assert_eq!(summary, [("https://e.com/2", "show (2)"), ("https://e.com/3", "Show")]);
    }

    #[test]
    fn a_database_from_version_1_keeps_its_podcasts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DATABASE_FILE);
        let mut library = Library::open(&path).unwrap();
        library.add(&[podcast("Show", "https://e.com/1")]).unwrap();
        // As version 1.0.0 left it.
        library
            .conn
            .execute_batch("DROP TABLE episodes; ALTER TABLE podcasts DROP COLUMN since; PRAGMA user_version = 1;")
            .unwrap();
        drop(library);

        let library = Library::open(&path).unwrap();
        assert!(!library.is_new());
        assert_eq!(library.podcasts().unwrap().len(), 1);
        let version: i64 = library.conn.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        assert!(library.records().unwrap().sort_out(&[], dir.path(), naming::Scheme::Title, |_| true).is_ok());
    }

    #[test]
    fn a_database_from_version_2_keeps_its_podcasts_and_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DATABASE_FILE);
        let mut library = Library::open(&path).unwrap();
        library.add(&[podcast("Show", "https://e.com/1")]).unwrap();
        library
            .conn
            .execute_batch(
                "INSERT INTO episodes (dir, folder, file_name, url, title) VALUES ('d', 'd', 'a.mp3', 'u', 'A');
                 ALTER TABLE podcasts DROP COLUMN since;
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        drop(library);

        let library = Library::open(&path).unwrap();
        assert_eq!(library.podcasts().unwrap()[0].since, None);
        assert_eq!(library.recorded_in(Path::new("d")).unwrap().len(), 1);
        let version: i64 = library.conn.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn refuses_a_database_from_a_newer_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DATABASE_FILE);
        Connection::open(&path).unwrap().pragma_update(None, "user_version", 99).unwrap();
        let error = format!("{:#}", Library::open(&path).err().unwrap());
        assert!(error.ends_with("it was made by a newer version of the app"), "{error}");
    }
}
