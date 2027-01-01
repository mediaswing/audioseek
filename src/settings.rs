//! What the app remembers between runs, in `settings.json` in the user's
//! application data folder: the OPML file and download folder last used, the
//! language, the appearance, how episodes' files are named, whether to play sounds, and
//! whether to check for updates.

use std::path::{Path, PathBuf};

use anyhow::Context;
use serde_json::{Value, json};

use crate::i18n::{Language, t};
use crate::naming::Scheme;

/// The window's colours and font weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Standard,
    HighContrast,
}

impl Appearance {
    pub const ALL: [Appearance; 2] = [Appearance::Standard, Appearance::HighContrast];

    fn key(self) -> &'static str {
        match self {
            Appearance::Standard => "standard",
            Appearance::HighContrast => "high-contrast",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub opml_path: Option<PathBuf>,
    pub download_dir: PathBuf,
    /// `None` follows the computer's language.
    pub language: Option<Language>,
    pub appearance: Appearance,
    /// How episodes' files are named.
    pub naming: Scheme,
    /// Play a sound when something works, fails, or opens a dialog box.
    pub play_sounds: bool,
    /// Ask GitHub for the latest version number when the app starts.
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            opml_path: None,
            download_dir: default_download_dir(),
            language: None,
            appearance: Appearance::Standard,
            naming: Scheme::DateTime,
            play_sounds: true,
            check_updates: true,
        }
    }
}

/// A Podcasts folder in Downloads, or in the home folder if there's no Downloads.
pub fn default_download_dir() -> PathBuf {
    dirs::download_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir).join("Podcasts")
}

/// The app's folder for its settings and log: `%APPDATA%` on Windows,
/// `~/Library/Application Support` on macOS and `~/.config` on Linux, each with
/// a `PodcastDownloader` folder.
pub fn data_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("PodcastDownloader")
}

/// Where settings are kept: a file, or nowhere, for the tests.
pub struct Store {
    path: Option<PathBuf>,
}

impl Store {
    pub fn open(path: &Path) -> Self {
        Self { path: Some(path.to_owned()) }
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self { path: None }
    }

    pub fn default_path() -> PathBuf {
        data_dir().join("settings.json")
    }

    /// The saved settings. A setting that is missing or can't be understood
    /// keeps its default; only a file that can't be read at all is an error.
    pub fn load(&self) -> anyhow::Result<Settings> {
        let mut settings = Settings::default();
        let Some(path) = &self.path else { return Ok(settings) };
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(settings),
            Err(e) => return Err(e).with_context(|| t!("error-path-not-read", path = path.display().to_string())),
        };
        let value: Value =
            serde_json::from_str(&text).with_context(|| t!("error-path-damaged", path = path.display().to_string()))?;
        if let Some(p) = value["opml_path"].as_str().filter(|p| !p.is_empty()) {
            settings.opml_path = Some(PathBuf::from(p));
        }
        if let Some(p) = value["download_dir"].as_str().filter(|p| !p.is_empty()) {
            settings.download_dir = PathBuf::from(p);
        }
        settings.language = Language::ALL.into_iter().find(|l| value["language"].as_str() == Some(l.code()));
        if let Some(a) = Appearance::ALL.into_iter().find(|a| value["appearance"].as_str() == Some(a.key())) {
            settings.appearance = a;
        }
        if let Some(s) = Scheme::ALL.into_iter().find(|s| value["naming"].as_str() == Some(s.key())) {
            settings.naming = s;
        }
        if let Some(play) = value["play_sounds"].as_bool() {
            settings.play_sounds = play;
        }
        if let Some(check) = value["check_updates"].as_bool() {
            settings.check_updates = check;
        }
        Ok(settings)
    }

    pub fn save(&self, settings: &Settings) -> anyhow::Result<()> {
        let Some(path) = &self.path else { return Ok(()) };
        let value = json!({
            "opml_path": settings.opml_path.as_deref().map(|p| p.display().to_string()),
            "download_dir": settings.download_dir.display().to_string(),
            "language": settings.language.map(Language::code),
            "appearance": settings.appearance.key(),
            "naming": settings.naming.key(),
            "play_sounds": settings.play_sounds,
            "check_updates": settings.check_updates,
        });
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| t!("error-path-not-made", path = dir.display().to_string()))?;
        }
        // Written beside it then renamed, so a crash can't leave half a file.
        let temporary = path.with_extension("json.new");
        std::fs::write(&temporary, serde_json::to_string_pretty(&value)?)
            .with_context(|| t!("error-path-not-written", path = temporary.display().to_string()))?;
        std::fs::rename(&temporary, path)
            .with_context(|| t!("error-path-not-written", path = path.display().to_string()))
    }

    /// Copies a file that can't be understood to `settings.damaged.json` beside
    /// it, as the next change saved will replace it. Returns the copy's path.
    pub fn keep_damaged(&self) -> Option<PathBuf> {
        let path = self.path.as_deref()?;
        let copy = path.with_extension("damaged.json");
        match std::fs::copy(path, &copy) {
            Ok(_) => Some(copy),
            Err(e) => {
                log::warn!("Could not copy {} to {}: {e}", path.display(), copy.display());
                None
            }
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_saved_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("nested").join("settings.json"));
        assert_eq!(store.load().unwrap(), Settings::default(), "nothing saved yet");
        let settings = Settings {
            opml_path: Some(dir.path().join("feeds.opml")),
            download_dir: dir.path().join("out"),
            language: Some(Language::French),
            appearance: Appearance::HighContrast,
            naming: Scheme::DateTitle,
            play_sounds: false,
            check_updates: false,
        };
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap(), settings);
    }

    #[test]
    fn unknown_values_keep_their_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"language": "tlh", "appearance": "purple", "naming": 7, "play_sounds": "loud", "extra": 1}"#,
        )
        .unwrap();
        assert_eq!(Store::open(&path).load().unwrap(), Settings::default());
        std::fs::write(&path, "not json").unwrap();
        let store = Store::open(&path);
        assert!(store.load().is_err());
        let copy = store.keep_damaged().unwrap();
        store.save(&Settings::default()).unwrap();
        assert_eq!(copy, dir.path().join("settings.damaged.json"));
        assert_eq!(std::fs::read_to_string(copy).unwrap(), "not json");
    }
}
