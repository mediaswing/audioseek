//! Downloading every episode of every podcast, on a background thread so the
//! window keeps answering the keyboard and the screen reader. It reports back
//! with [`Msg`]s.
//!
//! Every feed is read first. Then the start of an episode is downloaded for a
//! few seconds to measure the connection, and the window is sent an
//! [`Estimate`] of how long the downloads will take, which it asks the user
//! about. Downloading starts only when the user says yes.
//!
//! Each podcast gets the folder named for it in [`crate::library`], and each
//! episode a file named by [`crate::naming`]. A file under an episode's name
//! from an early, unreleased version is renamed to its new name first. An episode whose file
//! is already there is skipped, so running it again only fetches what is new.
//! Files are written as `.part` first and renamed when complete, so a download
//! that is stopped or fails never leaves a file that looks finished. Stopping
//! deletes every `.part` file in the folders of the podcasts being downloaded.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::time::{Duration, Instant};

use anyhow::Context;

use crate::feed;
use crate::library::Saved;
use crate::naming::{self, Planned};
use crate::worker::{Msg, Reporter, sentence};

/// What a run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    pub downloaded: usize,
    /// Already there from before.
    pub skipped: usize,
    pub failed: usize,
    /// Feeds that couldn't be read.
    pub failed_feeds: usize,
    pub stopped: bool,
    /// The estimate was shown and the user chose not to download.
    pub declined: bool,
    /// A sentence for each episode or feed that failed, for the download record.
    pub failures: Vec<String>,
}

impl Summary {
    /// The status bar's words for it.
    pub fn sentence(&self) -> String {
        let start = if self.stopped { "Stopped" } else { "Finished" };
        let mut text =
            format!("{start}. Downloaded {}, {} already downloaded", plural(self.downloaded, "episode"), self.skipped);
        if self.failed > 0 {
            text.push_str(&format!(", {} could not be downloaded", self.failed));
        }
        if self.failed_feeds > 0 {
            text.push_str(&format!(", and {} could not be read", plural(self.failed_feeds, "feed")));
        }
        text.push('.');
        text
    }
}

pub fn plural(count: usize, word: &str) -> String {
    if count == 1 { format!("1 {word}") } else { format!("{count} {word}s") }
}

/// Lets the window pause or stop the downloads while they run.
#[derive(Default)]
pub struct Control {
    stop: AtomicBool,
    paused: AtomicBool,
    /// How many times it has been paused, so that measuring the connection can
    /// tell if it was, even once it has been resumed.
    pauses: AtomicUsize,
    /// The answer to the estimate: 0 not yet, 1 download, 2 don't.
    answer: AtomicU8,
    /// The downloads have ended, and their unfinished files been removed.
    finished: AtomicBool,
}

impl Control {
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Whether Stop has been asked for. Unlike `should_stop`, never waits.
    pub fn is_stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    pub fn set_paused(&self, paused: bool) {
        if paused {
            self.pauses.fetch_add(1, Ordering::SeqCst);
        }
        self.paused.store(paused, Ordering::SeqCst);
    }

    /// Waits up to `limit` for the downloads to end. Returns whether they did.
    pub fn wait_until_finished(&self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        while !self.finished.load(Ordering::SeqCst) {
            if Instant::now() >= end {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        true
    }

    /// Answers the estimate: whether to go ahead and download.
    pub fn answer(&self, go: bool) {
        self.answer.store(if go { 1 } else { 2 }, Ordering::SeqCst);
    }

    /// Waits for the answer to the estimate: `None` if stopped first.
    fn wait_for_answer(&self) -> Option<bool> {
        loop {
            if self.stop.load(Ordering::SeqCst) {
                return None;
            }
            match self.answer.load(Ordering::SeqCst) {
                0 => std::thread::sleep(Duration::from_millis(50)),
                answer => return Some(answer == 1),
            }
        }
    }

    /// Waits while paused. Returns whether to stop.
    fn should_stop(&self) -> bool {
        while self.paused.load(Ordering::SeqCst) && !self.stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(100));
        }
        self.stop.load(Ordering::SeqCst)
    }
}

/// Starts downloading everything in `podcasts` into `folder`, each into its
/// own folder inside it.
pub fn start(rep: &Reporter, control: Arc<Control>, podcasts: Vec<Saved>, folder: PathBuf) {
    let rep = rep.clone();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&rep, &control, &podcasts, &folder)));
        let summary = result.unwrap_or_else(|_| {
            let mut summary = Summary { stopped: true, ..Summary::default() };
            failed(&rep, &mut summary, "Something went wrong while downloading.".to_owned());
            remove_all_part_files(&podcasts, &folder);
            summary
        });
        log::info!("Finished: {summary:?}");
        control.finished.store(true, Ordering::SeqCst);
        rep.send(Msg::Finished(summary));
    });
}

/// A podcast whose feed has been read, and the episodes of it still to download.
struct Waiting<'a> {
    podcast: &'a Saved,
    dir: PathBuf,
    episodes: Vec<Planned>,
}

fn run(rep: &Reporter, control: &Control, podcasts: &[Saved], folder: &Path) -> Summary {
    let mut summary = Summary::default();
    // Every feed is read first, so the window can say how long it will take.
    let mut jobs = Vec::new();
    for (index, podcast) in podcasts.iter().enumerate() {
        if control.should_stop() {
            summary.stopped = true;
            break;
        }
        rep.send(Msg::Status(format!("Reading the feed for {}.", podcast.title)));
        rep.send(Msg::Progress(0.0, format!("Reading feed {} of {}", index + 1, podcasts.len())));
        let feed = match read_feed(&podcast.feed_url, control) {
            None => {
                summary.stopped = true;
                break;
            }
            Some(Ok(feed)) => feed,
            Some(Err(e)) => {
                log::warn!("Could not read the feed {}: {e:#}", podcast.feed_url);
                summary.failed_feeds += 1;
                failed(rep, &mut summary, format!("{}: the feed could not be read. {}", podcast.title, sentence(&e)));
                continue;
            }
        };
        let planned = naming::plan(&feed.episodes);
        let dir = folder.join(&podcast.folder);
        rename_old_files(&planned, &dir);
        let (episodes, there): (Vec<Planned>, Vec<Planned>) =
            planned.into_iter().partition(|p| !is_complete(&dir.join(&p.file_name)));
        summary.skipped += there.len();
        log::info!("{}: {} already downloaded, {} to download.", podcast.title, there.len(), episodes.len());
        if !episodes.is_empty() {
            jobs.push(Waiting { podcast, dir, episodes });
        }
    }
    if !summary.stopped && !jobs.is_empty() {
        let episodes: Vec<&feed::Episode> = jobs.iter().flat_map(|j| &j.episodes).map(|p| &p.episode).collect();
        rep.send(Msg::Status("Measuring the speed of your connection.".to_owned()));
        rep.send(Msg::Progress(0.0, "Measuring the speed of your connection".to_owned()));
        let speed = measure_speed(&episodes[0].url, control);
        // Stopped while measuring: there is nothing left to ask about.
        if control.is_stopping() {
            summary.stopped = true;
        } else {
            let estimate = Estimate::new(&episodes, summary.skipped, summary.failed_feeds, speed);
            log::info!("Estimate: {estimate:?}");
            rep.send(Msg::Estimate(estimate));
            match control.wait_for_answer() {
                Some(true) => download_all(rep, control, &jobs, &mut summary),
                Some(false) => summary.declined = true,
                None => summary.stopped = true,
            }
        }
    }
    if summary.stopped {
        // The download that was stopped has removed its own; this takes any
        // left from before, such as when the app was closed mid-download.
        remove_all_part_files(podcasts, folder);
    }
    let done = !summary.stopped && !summary.declined;
    rep.send(Msg::Progress(if done { 1.0 } else { 0.0 }, String::new()));
    summary
}

/// Deletes the unfinished downloads in the folder of each of `podcasts`.
fn remove_all_part_files(podcasts: &[Saved], folder: &Path) {
    for podcast in podcasts {
        remove_part_files(&folder.join(&podcast.folder));
    }
}

/// Deletes the unfinished downloads, the `.part` files, in `dir`.
fn remove_part_files(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "part") && entry.file_type().is_ok_and(|t| t.is_file()) {
            match std::fs::remove_file(&path) {
                Ok(()) => log::info!("Removed {}", path.display()),
                Err(e) => log::warn!("Could not remove {}: {e}", path.display()),
            }
        }
    }
}

fn download_all(rep: &Reporter, control: &Control, jobs: &[Waiting], summary: &mut Summary) {
    let count = jobs.len() as f32;
    for (index, job) in jobs.iter().enumerate() {
        let Waiting { podcast, dir, episodes } = job;
        let place = format!("Podcast {} of {}", index + 1, jobs.len());
        if let Err(e) = std::fs::create_dir_all(dir) {
            log::warn!("Could not make {}: {e}", dir.display());
            summary.failed += episodes.len();
            failed(rep, summary, format!("{}: the folder {} could not be made: {e}.", podcast.title, dir.display()));
            continue;
        }
        for (number, episode) in episodes.iter().enumerate() {
            if control.should_stop() {
                summary.stopped = true;
                return;
            }
            let path = dir.join(&episode.file_name);
            let label = format!("{place}, episode {} of {}", number + 1, episodes.len());
            rep.send(Msg::Status(format!("Downloading {} from {}.", episode.file_name, podcast.title)));
            let done_before = (index as f32 + number as f32 / episodes.len() as f32) / count;
            let share = 1.0 / count / episodes.len() as f32;
            let progress = |fraction: Option<f32>| {
                let text = match fraction {
                    Some(f) => format!("{label}: {:.0}%", f * 100.0),
                    None => label.clone(),
                };
                rep.send(Msg::Progress(done_before + share * fraction.unwrap_or(0.0), text));
            };
            match download(&episode.episode.url, &path, control, progress) {
                Ok(true) => {
                    summary.downloaded += 1;
                    rep.send(Msg::Downloaded(format!("{}: downloaded {}.", podcast.title, episode.file_name)));
                }
                Ok(false) => {
                    summary.stopped = true;
                    return;
                }
                Err(e) => {
                    log::warn!("Could not download {}: {e:#}", episode.episode.url);
                    summary.failed += 1;
                    let text = format!(
                        "{}: {} ({}) could not be downloaded. {}",
                        podcast.title,
                        episode.file_name,
                        episode.episode.title,
                        sentence(&e)
                    );
                    failed(rep, summary, text);
                }
            }
        }
    }
}

/// How fast the connection is, measured on the start of an episode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speed {
    pub bytes_per_second: f64,
    /// How long a server takes to start sending, which every episode costs.
    pub start_seconds: f64,
}

/// Measures how fast the connection is, on the start of `url`. Time spent
/// paused would make it look slow, so if it is paused meanwhile it is measured
/// again once resumed. `None` if it couldn't be measured, or was stopped.
fn measure_speed(url: &str, control: &Control) -> Option<Speed> {
    loop {
        let pauses = control.pauses.load(Ordering::SeqCst);
        if control.should_stop() {
            return None;
        }
        let speed = measure_speed_once(url, control);
        if control.is_stopping() || control.pauses.load(Ordering::SeqCst) == pauses {
            return speed;
        }
    }
}

/// Downloads the start of `url` for a few seconds, keeping nothing, to see how
/// fast the connection is. Wrong if paused meanwhile.
fn measure_speed_once(url: &str, control: &Control) -> Option<Speed> {
    const LONGEST: Duration = Duration::from_secs(4);
    const MOST: u64 = 16 * 1024 * 1024;
    let parsed = url::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let asked = Instant::now();
    let pieces = fetch_in_background(url);
    match wait(&pieces, control, STALL) {
        Wait::Got(Piece::Started(_)) => {}
        Wait::Got(Piece::Failed(e)) => {
            log::info!("Could not measure the speed: {e:#}");
            return None;
        }
        _ => return None,
    }
    let start_seconds = asked.elapsed().as_secs_f64();
    let began = Instant::now();
    let mut got: u64 = 0;
    while began.elapsed() < LONGEST && got < MOST {
        match wait(&pieces, control, LONGEST.saturating_sub(began.elapsed())) {
            Wait::Got(Piece::Data(data)) => got += data.len() as u64,
            Wait::Got(Piece::Failed(e)) => {
                log::info!("Could not measure the speed: {e:#}");
                break;
            }
            _ => break,
        }
    }
    let seconds = began.elapsed().as_secs_f64();
    // Too little to go on, as when the episode is tiny.
    if got < 64 * 1024 || seconds < 0.05 {
        return None;
    }
    Some(Speed { bytes_per_second: got as f64 / seconds, start_seconds })
}

/// The episodes waiting to be downloaded, and how long they are likely to take.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    pub episodes: usize,
    /// Already downloaded, so skipped.
    pub skipped: usize,
    /// Feeds that couldn't be read, so whose episodes aren't counted.
    pub failed_feeds: usize,
    pub bytes: u64,
    /// How many of the episodes the feeds gave a size for.
    pub sized: usize,
    /// `None` if the connection's speed couldn't be measured.
    pub seconds: Option<f64>,
}

/// About an hour of audio, for an episode whose feed doesn't give its size.
const TYPICAL_EPISODE_BYTES: u64 = 50 * 1000 * 1000;

impl Estimate {
    fn new(episodes: &[&feed::Episode], skipped: usize, failed_feeds: usize, speed: Option<Speed>) -> Self {
        let sizes: Vec<u64> = episodes.iter().filter_map(|e| e.length).collect();
        // An episode without a size is taken to be as big as the others.
        let typical =
            if sizes.is_empty() { TYPICAL_EPISODE_BYTES } else { sizes.iter().sum::<u64>() / sizes.len() as u64 };
        let bytes = episodes.iter().map(|e| e.length.unwrap_or(typical)).sum();
        let seconds = speed.map(|s| bytes as f64 / s.bytes_per_second + episodes.len() as f64 * s.start_seconds);
        Self { episodes: episodes.len(), skipped, failed_feeds, bytes, sized: sizes.len(), seconds }
    }

    /// The dialog box's words for it.
    pub fn question(&self) -> String {
        let mut text = format!(
            "There {} to download",
            if self.episodes == 1 { "is 1 episode".to_owned() } else { format!("are {} episodes", self.episodes) }
        );
        if self.skipped > 0 {
            text.push_str(&format!(", besides {} already downloaded", self.skipped));
        }
        let about = if self.sized == self.episodes { "" } else { "roughly " };
        text.push_str(&format!(", {about}{} in all. ", size(self.bytes)));
        if self.failed_feeds > 0 {
            let whose = if self.failed_feeds == 1 { "its" } else { "their" };
            text.push_str(&format!(
                "{} could not be read, so {whose} episodes aren't counted. ",
                plural(self.failed_feeds, "feed")
            ));
        }
        match self.seconds {
            Some(seconds) => text.push_str(&format!(
                "At the speed your connection has now, this is likely to take {}. ",
                duration(seconds)
            )),
            None => text
                .push_str("The speed of your connection couldn't be measured, so how long it will take isn't known. "),
        }
        text.push_str("Do you want to start downloading?");
        text
    }
}

/// A number of bytes in the units people know, as file managers show them.
pub fn size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        format!("{:.1} GB", b / 1e9)
    } else if b >= 1e6 {
        format!("{:.0} MB", b / 1e6)
    } else {
        "less than 1 MB".to_owned()
    }
}

/// A rough length of time, in words.
pub fn duration(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as u64;
    match minutes {
        0 => "less than a minute".to_owned(),
        1..60 => format!("about {}", plural(minutes as usize, "minute")),
        60..2880 => {
            // To the nearest quarter of an hour, as nobody needs it closer.
            let quarters = (seconds / 900.0).round() as u64;
            let (hours, quarter) = (quarters / 4, quarters % 4);
            let hours = plural(hours as usize, "hour");
            match quarter {
                0 => format!("about {hours}"),
                1 => format!("about {hours} and a quarter"),
                2 => format!("about {hours} and a half"),
                _ => format!("about {hours} and three quarters"),
            }
        }
        _ => format!("about {}", plural((seconds / 86400.0).round() as usize, "day")),
    }
}

/// Tells the window that something failed, and keeps it for the download record.
fn failed(rep: &Reporter, summary: &mut Summary, text: String) {
    summary.failures.push(text.clone());
    rep.send(Msg::Failed(text));
}

/// Renames each episode's file from the name an early version gave it to its name now,
/// so it isn't downloaded again. One that can't be renamed is left alone, and
/// its episode is downloaded under the new name.
fn rename_old_files(planned: &[Planned], dir: &Path) {
    for episode in planned {
        let Some(old_name) = &episode.old_name else { continue };
        let (old, new) = (dir.join(old_name), dir.join(&episode.file_name));
        if !is_complete(&old) || new.exists() {
            continue;
        }
        match std::fs::rename(&old, &new) {
            Ok(()) => log::info!("Renamed {} to {}", old.display(), episode.file_name),
            Err(e) => log::warn!("Could not rename {} to {}: {e}", old.display(), episode.file_name),
        }
    }
}

/// Whether a finished download is already at `path`.
fn is_complete(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 0)
}

/// Downloads `url` to `path`. Returns `false` if stopped first, leaving nothing behind.
fn download(url: &str, path: &Path, control: &Control, progress: impl Fn(Option<f32>)) -> anyhow::Result<bool> {
    let parsed = url::Url::parse(url).context("the episode's address isn't a web address")?;
    anyhow::ensure!(matches!(parsed.scheme(), "http" | "https"), "the episode's address isn't a web address");
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);

    let pieces = fetch_in_background(url);
    let total = match wait(&pieces, control, STALL) {
        Wait::Got(Piece::Started(total)) => total,
        Wait::Got(Piece::Failed(e)) => return Err(e),
        Wait::Got(_) | Wait::Gone => anyhow::bail!("the server didn't send the episode"),
        Wait::Silent => anyhow::bail!("the server didn't answer"),
        Wait::Stopped => return Ok(false),
    };
    let mut file = std::fs::File::create(&part).with_context(|| format!("{} could not be made", part.display()))?;
    let result = (|| {
        let mut got: u64 = 0;
        let mut last_report = Instant::now();
        progress(total.map(|_| 0.0));
        loop {
            let data = match wait(&pieces, control, STALL) {
                Wait::Got(Piece::Data(data)) => data,
                Wait::Got(Piece::Done) => break,
                Wait::Got(Piece::Failed(e)) => return Err(e),
                Wait::Got(Piece::Started(_)) | Wait::Gone => anyhow::bail!("the download was cut off"),
                Wait::Silent => anyhow::bail!("the server stopped sending the episode"),
                Wait::Stopped => return Ok(false),
            };
            file.write_all(&data).context("the file could not be written; is the disk full?")?;
            got += data.len() as u64;
            if last_report.elapsed() > Duration::from_millis(250) {
                last_report = Instant::now();
                progress(total.map(|t| (got as f32 / t as f32).min(1.0)));
            }
        }
        anyhow::ensure!(got > 0, "the server sent an empty file");
        if let Some(total) = total {
            anyhow::ensure!(got >= total, "the download was cut off");
        }
        file.sync_all().context("the file could not be written")?;
        Ok(true)
    })();
    drop(file);
    match result {
        Ok(true) => {
            std::fs::rename(&part, path).with_context(|| format!("{} could not be saved", path.display()))?;
            Ok(true)
        }
        other => {
            let _ = std::fs::remove_file(&part);
            other
        }
    }
}

/// How long a server may send nothing before an episode is given up on.
const STALL: Duration = if cfg!(test) { Duration::from_secs(2) } else { Duration::from_secs(60) };

/// How long a feed may take to download in all.
const FEED_LIMIT: Duration = Duration::from_secs(10 * 60);

/// What a download running on a thread of its own sends back.
enum Piece {
    /// The server has answered, with the file's size if it gave one.
    Started(Option<u64>),
    Data(Vec<u8>),
    /// All of it has come.
    Done,
    Failed(anyhow::Error),
}

/// Downloads `url` on a thread of its own, sending back what comes. Waiting
/// on the network happens there, so a slow or silent server never holds up
/// Stop. The thread ends when the download does or the receiver is dropped.
fn fetch_in_background(url: &str) -> Receiver<Piece> {
    // A few pieces ahead at most, so a slow disk doesn't fill the memory.
    let (tx, rx) = sync_channel(4);
    let url = url.to_owned();
    std::thread::spawn(move || {
        let reply = match feed::agent().get(&url).call() {
            Ok(reply) => reply,
            Err(e) => {
                let _ = tx.send(Piece::Failed(anyhow::Error::new(e).context("the server didn't send the episode")));
                return;
            }
        };
        let total = reply.body().content_length().filter(|n| *n > 0);
        if tx.send(Piece::Started(total)).is_err() {
            return;
        }
        let mut reader = reply.into_body().into_with_config().limit(u64::MAX).reader();
        loop {
            let mut buffer = vec![0u8; 256 * 1024];
            let piece = match reader.read(&mut buffer) {
                Ok(0) => Piece::Done,
                Ok(read) => {
                    buffer.truncate(read);
                    Piece::Data(buffer)
                }
                Err(e) => Piece::Failed(anyhow::Error::new(e).context("the download was cut off")),
            };
            let last = !matches!(piece, Piece::Data(_));
            if tx.send(piece).is_err() || last {
                return;
            }
        }
    });
    rx
}

/// Reads a feed on a thread of its own, so Stop needn't wait for it. `None`
/// if stopped first.
fn read_feed(url: &str, control: &Control) -> Option<anyhow::Result<feed::Feed>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let url = url.to_owned();
    std::thread::spawn(move || {
        let _ = tx.send(feed::fetch(&url));
    });
    match wait(&rx, control, FEED_LIMIT) {
        Wait::Got(result) => Some(result),
        Wait::Stopped => None,
        Wait::Silent => Some(Err(anyhow::anyhow!("the feed took more than 10 minutes to download"))),
        Wait::Gone => Some(Err(anyhow::anyhow!("something went wrong reading the feed"))),
    }
}

/// What [`wait`] got.
enum Wait<T> {
    Got(T),
    Stopped,
    /// Nothing came in time.
    Silent,
    /// The thread sending ended without sending.
    Gone,
}

/// Waits for the next thing from `rx`, looking for Stop ten times a second.
/// Gives up after `patience` without anything; time paused isn't counted.
fn wait<T>(rx: &Receiver<T>, control: &Control, patience: Duration) -> Wait<T> {
    const TICK: Duration = Duration::from_millis(100);
    let mut waited = Duration::ZERO;
    loop {
        if control.should_stop() {
            return Wait::Stopped;
        }
        match rx.recv_timeout(TICK.min(patience)) {
            Ok(value) => return Wait::Got(value),
            Err(RecvTimeoutError::Timeout) => {
                waited += TICK;
                if waited >= patience {
                    return Wait::Silent;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return Wait::Gone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{Episode, PubDate};

    #[test]
    fn renames_files_named_as_early_versions_did() {
        let episode = |url: &str, hour: u32| Episode {
            title: "Episode".into(),
            url: url.into(),
            mime: None,
            date: Some(PubDate { year: 2024, month: 3, day: 5, seconds: hour * 3600 }),
            length: None,
        };
        // Newest first, as feeds have them.
        let planned = naming::plan(&[
            episode("https://e.com/c.mp3", 20),
            episode("https://e.com/b.mp3", 14),
            episode("https://e.com/a.mp3", 8),
        ]);
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        std::fs::write(file("2024-03-05.mp3"), b"a").unwrap();
        // Left from a download that never finished.
        std::fs::write(file("2024-03-05 (2).mp3"), b"").unwrap();
        // Downloaded under both names: the new one is kept as it is.
        std::fs::write(file("2024-03-05 (3).mp3"), b"c old").unwrap();
        std::fs::write(file("05-03-24-20-00.mp3"), b"c new").unwrap();

        rename_old_files(&planned, dir.path());
        assert_eq!(std::fs::read(file("05-03-24-08-00.mp3")).unwrap(), b"a");
        assert!(!file("2024-03-05.mp3").exists());
        assert!(!file("05-03-24-14-00.mp3").exists(), "an empty file isn't a download");
        assert_eq!(std::fs::read(file("05-03-24-20-00.mp3")).unwrap(), b"c new");
        assert!(file("2024-03-05 (3).mp3").exists());
    }

    #[test]
    fn sums_up_a_run() {
        let summary = Summary { downloaded: 1, skipped: 4, failed: 2, failed_feeds: 1, ..Summary::default() };
        assert_eq!(
            summary.sentence(),
            "Finished. Downloaded 1 episode, 4 already downloaded, 2 could not be downloaded, and 1 feed could not be read."
        );
        let stopped = Summary { downloaded: 3, stopped: true, ..Summary::default() };
        assert_eq!(stopped.sentence(), "Stopped. Downloaded 3 episodes, 0 already downloaded.");
    }

    #[test]
    fn says_how_long_the_downloads_will_take() {
        let episode = |length| Episode { title: String::new(), url: String::new(), mime: None, date: None, length };
        let (a, b, c) = (episode(Some(40_000_000)), episode(Some(60_000_000)), episode(None));
        let fast = Speed { bytes_per_second: 1_000_000.0, start_seconds: 0.5 };

        // The one without a size is taken to be as big as the others.
        let estimate = Estimate::new(&[&a, &b, &c], 7, 0, Some(fast));
        assert_eq!(estimate.bytes, 150_000_000);
        assert_eq!(estimate.seconds, Some(151.5));
        assert_eq!(
            estimate.question(),
            "There are 3 episodes to download, besides 7 already downloaded, roughly 150 MB in all. At the speed \
             your connection has now, this is likely to take about 3 minutes. Do you want to start downloading?"
        );

        assert!(
            Estimate::new(&[&a], 0, 2, Some(fast))
                .question()
                .contains(" 40 MB in all. 2 feeds could not be read, so their episodes aren't counted. At the speed ")
        );

        let estimate = Estimate::new(&[&a], 0, 0, None);
        assert_eq!(
            estimate.question(),
            "There is 1 episode to download, 40 MB in all. The speed of your connection couldn't be measured, so how \
             long it will take isn't known. Do you want to start downloading?"
        );
        assert_eq!(Estimate::new(&[&c], 0, 0, None).bytes, TYPICAL_EPISODE_BYTES);
    }

    #[test]
    fn puts_sizes_and_times_into_words() {
        assert_eq!(size(400_000), "less than 1 MB");
        assert_eq!(size(56_400_000), "56 MB");
        assert_eq!(size(2_345_000_000), "2.3 GB");
        assert_eq!(duration(20.0), "less than a minute");
        assert_eq!(duration(70.0), "about 1 minute");
        assert_eq!(duration(25.0 * 60.0), "about 25 minutes");
        assert_eq!(duration(3600.0), "about 1 hour");
        assert_eq!(duration(2.0 * 3600.0 + 50.0 * 60.0), "about 2 hours and three quarters");
        assert_eq!(duration(5.0 * 3600.0 + 25.0 * 60.0), "about 5 hours and a half");
        assert_eq!(duration(3.0 * 86400.0), "about 3 days");
    }

    #[test]
    fn stopping_removes_unfinished_downloads() {
        let dir = tempfile::tempdir().unwrap();
        let show = dir.path().join("Show");
        std::fs::create_dir(&show).unwrap();
        for name in ["05-03-24-08-00.mp3", "05-03-24-18-00.mp3.part", "06-03-24-09-00.m4a.part"] {
            std::fs::write(show.join(name), b"x").unwrap();
        }
        let podcast = Saved {
            id: 1,
            title: "Show".into(),
            feed_url: "https://example.com/feed.xml".into(),
            folder: "Show".into(),
            selected: true,
        };
        let control = Control::default();
        control.request_stop();
        let (tx, _rx) = std::sync::mpsc::channel();
        let rep = Reporter::new(tx, egui::Context::default());

        let summary = run(&rep, &control, &[podcast], dir.path());
        assert!(summary.stopped);
        let left: Vec<_> = std::fs::read_dir(&show).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["05-03-24-08-00.mp3"], "finished episodes are kept");
    }

    /// A server that sends the start of a 1 MB episode, then nothing more.
    fn stalling_server() -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/episode.mp3", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let mut request = [0u8; 4096];
                    let _ = stream.read(&mut request);
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\nthe start");
                    std::thread::sleep(Duration::from_secs(30));
                });
            }
        });
        address
    }

    #[test]
    fn stop_is_acted_on_at_once_while_a_server_sends_nothing() {
        let address = stalling_server();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.mp3");
        let control = Arc::new(Control::default());
        let stopper = control.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            stopper.request_stop();
        });
        let began = Instant::now();
        assert!(!download(&address, &path, &control, |_| {}).unwrap(), "stopped");
        assert!(began.elapsed() < Duration::from_millis(1500), "took {:?}", began.elapsed());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "the .part file is removed");
    }

    #[test]
    fn closing_the_app_can_wait_for_the_downloads_to_tidy_up() {
        let dir = tempfile::tempdir().unwrap();
        let show = dir.path().join("Show");
        std::fs::create_dir(&show).unwrap();
        std::fs::write(show.join("05-03-24-08-00.mp3.part"), b"x").unwrap();
        let podcast =
            Saved { id: 1, title: "Show".into(), feed_url: stalling_server(), folder: "Show".into(), selected: true };
        let (tx, _rx) = std::sync::mpsc::channel();
        let control = Arc::new(Control::default());
        start(&Reporter::new(tx, egui::Context::default()), control.clone(), vec![podcast], dir.path().to_owned());
        std::thread::sleep(Duration::from_millis(300));
        assert!(!control.wait_until_finished(Duration::from_millis(100)), "still reading the feed");
        // As the window does when it closes.
        control.request_stop();
        assert!(control.wait_until_finished(Duration::from_secs(1)));
        assert_eq!(std::fs::read_dir(&show).unwrap().count(), 0, "the .part file is removed");
    }

    /// A server with a feed at `/feed.xml` whose one episode stalls, as
    /// [`stalling_server`]'s does. Returns the feed's address.
    fn feed_with_a_stalling_episode() -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let feed = format!(
            r#"<rss><channel><title>Show</title><item><title>Only</title>
<pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate><enclosure url="{address}/episode.mp3" type="audio/mpeg"/></item>
</channel></rss>"#
        );
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let feed = feed.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let mut request = [0u8; 4096];
                    let read = stream.read(&mut request).unwrap_or(0);
                    if String::from_utf8_lossy(&request[..read]).starts_with("GET /feed.xml ") {
                        let head =
                            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", feed.len());
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(feed.as_bytes());
                    } else {
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\nthe start");
                        std::thread::sleep(Duration::from_secs(30));
                    }
                });
            }
        });
        format!("{address}/feed.xml")
    }

    #[test]
    fn stopping_while_the_speed_is_measured_asks_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_owned();
        let podcast = Saved {
            id: 1,
            title: "Show".into(),
            feed_url: feed_with_a_stalling_episode(),
            folder: "Show".into(),
            selected: true,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let rep = Reporter::new(tx, egui::Context::default());
        let control = Arc::new(Control::default());
        let running = {
            let control = control.clone();
            std::thread::spawn(move || run(&rep, &control, &[podcast], &folder))
        };
        loop {
            match rx.recv_timeout(Duration::from_secs(10)).expect("the speed is never measured") {
                Msg::Status(text) if text.starts_with("Measuring") => break,
                Msg::Estimate(_) => panic!("an estimate before measuring"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        control.request_stop();
        let summary = running.join().unwrap();
        assert!(summary.stopped && !summary.declined, "{summary:?}");
        assert!(!rx.try_iter().any(|msg| matches!(msg, Msg::Estimate(_))), "nothing is asked once stopped");
    }

    #[test]
    fn pausing_while_the_speed_is_measured_doesnt_count_against_it() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/episode.mp3", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let mut request = [0u8; 4096];
                    let _ = stream.read(&mut request);
                    // Long enough for the pause to come before the answer.
                    std::thread::sleep(Duration::from_millis(400));
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 20000000\r\n\r\n");
                    let _ = stream.write_all(&vec![0u8; 200_000]);
                    std::thread::sleep(Duration::from_millis(100));
                    let _ = stream.write_all(&vec![0u8; 19_800_000]);
                });
            }
        });
        let control = Arc::new(Control::default());
        let pauser = control.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            pauser.set_paused(true);
            std::thread::sleep(Duration::from_secs(3));
            pauser.set_paused(false);
        });
        let speed = measure_speed(&address, &control).expect("measured again once resumed");
        assert!(speed.start_seconds < 2.0, "{speed:?}");
    }

    #[test]
    fn a_server_that_stops_sending_is_given_up_on() {
        let address = stalling_server();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.mp3");
        let error = download(&address, &path, &Control::default(), |_| {}).unwrap_err();
        assert_eq!(error.to_string(), "the server stopped sending the episode");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "the .part file is removed");
    }

    #[test]
    fn refuses_addresses_that_arent_on_the_web() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.mp3");
        let error = download("file:///etc/passwd", &path, &Control::default(), |_| {}).unwrap_err();
        assert_eq!(error.to_string(), "the episode's address isn't a web address");
        assert!(!path.exists());
    }
}
