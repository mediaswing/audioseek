//! Downloading every episode of every podcast, on a background thread so the
//! window keeps answering the keyboard and the screen reader. It reports back
//! with [`Msg`]s.
//!
//! Every feed is read first, apart from that of a podcast whose episodes were
//! chosen one by one, which was read to list them. Then the start of an episode
//! is downloaded for a few seconds to measure the connection, and the window is
//! sent an [`Estimate`] of how long the downloads will take, which it asks the
//! user about. Downloading starts only when the user says yes.
//!
//! Each podcast gets the folder named for it in [`crate::library`], and each
//! episode a file named by [`crate::naming`]. An episode whose file is already
//! there, going by [`crate::records`], is skipped, so running it again only
//! fetches what is new.
//! Files are written as `.part` first and renamed when complete, so a download
//! that is stopped or fails never leaves a file that looks finished. Stopping
//! deletes every `.part` file in the folders of the podcasts being downloaded.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::time::{Duration, Instant};

use anyhow::Context;

use crate::feed;
use crate::i18n::{t, yes_no};
use crate::library::Saved;
use crate::naming::Scheme;
use crate::records::{Records, Sorted, Waiting};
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
        t!(
            "summary",
            stopped = yes_no(self.stopped),
            downloaded = self.downloaded,
            skipped = self.skipped,
            failed = self.failed,
            feeds = self.failed_feeds,
        )
    }
}

/// Lets the window pause or stop the downloads while they run.
#[derive(Default)]
pub struct Control {
    stop: AtomicBool,
    paused: AtomicBool,
    /// How many times it has been paused, so that a download, or measuring the
    /// connection, can tell if it was, even once it has been resumed.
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

/// A podcast to download, and which of its episodes.
pub struct Order {
    pub podcast: Saved,
    pub choice: Choice,
}

pub enum Choice {
    /// Every episode, from the podcast's own date on if it has one.
    All,
    /// Those with these addresses, whatever their date, out of the episodes
    /// its feed had when they were chosen.
    Picked { episodes: Vec<feed::Episode>, urls: HashSet<String> },
}

impl Order {
    fn wants(&self, episode: &feed::Episode) -> bool {
        match &self.choice {
            // One without a date may be new, so it isn't left out.
            Choice::All => self.podcast.since.is_none_or(|since| episode.date.is_none_or(|date| date >= since)),
            Choice::Picked { urls, .. } => urls.contains(&episode.url),
        }
    }
}

/// Starts downloading everything in `orders` into `folder`, each podcast into
/// its own folder inside it, with files named by `scheme`.
pub fn start(
    rep: &Reporter,
    control: Arc<Control>,
    records: Records,
    orders: Vec<Order>,
    folder: PathBuf,
    scheme: Scheme,
) {
    let rep = rep.clone();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(&rep, &control, &records, &orders, &folder, scheme)
        }));
        let summary = result.unwrap_or_else(|_| {
            let mut summary = Summary { stopped: true, ..Summary::default() };
            failed(&rep, &mut summary, t!("failed-outright"));
            remove_all_part_files(&orders, &folder);
            summary
        });
        log::info!("Finished: {summary:?}");
        control.finished.store(true, Ordering::SeqCst);
        rep.send(Msg::Finished(summary));
    });
}

/// A podcast whose feed has been read, and the episodes of it still to download.
struct Job<'a> {
    podcast: &'a Saved,
    dir: PathBuf,
    episodes: Vec<Waiting>,
}

fn run(
    rep: &Reporter,
    control: &Control,
    records: &Records,
    orders: &[Order],
    folder: &Path,
    scheme: Scheme,
) -> Summary {
    let mut summary = Summary::default();
    // Every feed is read first, so the window can say how long it will take.
    let mut jobs = Vec::new();
    for (index, order) in orders.iter().enumerate() {
        let podcast = &order.podcast;
        if control.should_stop() {
            summary.stopped = true;
            break;
        }
        let read;
        let all = match &order.choice {
            Choice::Picked { episodes, .. } => episodes,
            Choice::All => {
                rep.send(Msg::Status(t!("reading-feed", podcast = podcast.title.as_str())));
                rep.send(Msg::Progress(0.0, t!("progress-reading-feed", number = index + 1, total = orders.len())));
                match read_feed(&podcast.feed_url, control) {
                    None => {
                        summary.stopped = true;
                        break;
                    }
                    Some(Ok(feed)) => read = feed.episodes,
                    Some(Err(e)) => {
                        log::warn!("Could not read the feed of {} ({}): {e:#}", podcast.title, podcast.feed_url);
                        summary.failed_feeds += 1;
                        let text = t!("failed-feed", podcast = podcast.title.as_str(), reason = sentence(&e));
                        failed(rep, &mut summary, text);
                        continue;
                    }
                }
                &read
            }
        };
        let dir = folder.join(&podcast.folder);
        let sorted = records.sort_out(all, &dir, scheme, |episode| order.wants(episode));
        let Sorted { waiting: episodes, there } = match sorted {
            Ok(sorted) => sorted,
            Err(e) => {
                log::warn!("Could not tell what is downloaded in {}: {e:#}", dir.display());
                summary.failed += all.iter().filter(|e| order.wants(e)).count();
                failed(
                    rep,
                    &mut summary,
                    t!("failed-podcast", podcast = podcast.title.as_str(), reason = sentence(&e)),
                );
                continue;
            }
        };
        summary.skipped += there;
        log::info!("{}: {} already downloaded, {} to download.", podcast.title, there, episodes.len());
        if !episodes.is_empty() {
            jobs.push(Job { podcast, dir, episodes });
        }
    }
    if !summary.stopped && !jobs.is_empty() {
        let episodes: Vec<&feed::Episode> = jobs.iter().flat_map(|j| &j.episodes).map(|p| &p.episode).collect();
        rep.send(Msg::Status(t!("measuring-speed")));
        rep.send(Msg::Progress(0.0, t!("progress-measuring-speed")));
        let speed = measure_speed(&episodes[0].url, control);
        // Stopped while measuring: there is nothing left to ask about.
        if control.is_stopping() {
            summary.stopped = true;
        } else {
            let estimate = Estimate::new(&episodes, summary.skipped, summary.failed_feeds, speed);
            log::info!("Estimate: {estimate:?}");
            rep.send(Msg::Estimate(estimate));
            match control.wait_for_answer() {
                Some(true) => download_all(rep, control, records, &jobs, &mut summary),
                Some(false) => summary.declined = true,
                None => summary.stopped = true,
            }
        }
    }
    if summary.stopped {
        // The download that was stopped has removed its own; this takes any
        // left from before, such as when the app was closed mid-download.
        remove_all_part_files(orders, folder);
    }
    let done = !summary.stopped && !summary.declined;
    rep.send(Msg::Progress(if done { 1.0 } else { 0.0 }, String::new()));
    summary
}

/// Deletes the unfinished downloads in the folder of each podcast in `orders`.
fn remove_all_part_files(orders: &[Order], folder: &Path) {
    for order in orders {
        remove_part_files(&folder.join(&order.podcast.folder));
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

fn download_all(rep: &Reporter, control: &Control, records: &Records, jobs: &[Job], summary: &mut Summary) {
    let count = jobs.len() as f32;
    for (index, job) in jobs.iter().enumerate() {
        let Job { podcast, dir, episodes } = job;
        if let Err(e) = std::fs::create_dir_all(dir) {
            log::warn!("Could not make {}: {e}", dir.display());
            summary.failed += episodes.len();
            failed(
                rep,
                summary,
                t!(
                    "failed-folder",
                    podcast = podcast.title.as_str(),
                    folder = dir.display().to_string(),
                    error = e.to_string(),
                ),
            );
            continue;
        }
        for (number, Waiting { episode, record }) in episodes.iter().enumerate() {
            if control.should_stop() {
                summary.stopped = true;
                return;
            }
            let file_name = &record.file_name;
            let path = dir.join(file_name);
            rep.send(Msg::Status(t!("downloading-file", file = file_name.as_str(), podcast = podcast.title.as_str())));
            let done_before = (index as f32 + number as f32 / episodes.len() as f32) / count;
            let share = 1.0 / count / episodes.len() as f32;
            let progress = |fraction: Option<f32>| {
                let text = match fraction {
                    Some(f) => t!(
                        "progress-episode-percent",
                        podcast = index + 1,
                        podcasts = jobs.len(),
                        episode = number + 1,
                        episodes = episodes.len(),
                        percent = format!("{:.0}", f * 100.0),
                    ),
                    None => t!(
                        "progress-episode",
                        podcast = index + 1,
                        podcasts = jobs.len(),
                        episode = number + 1,
                        episodes = episodes.len(),
                    ),
                };
                rep.send(Msg::Progress(done_before + share * fraction.unwrap_or(0.0), text));
            };
            // Recorded first, so that a finished file is always in the record.
            let result =
                records.save(&mut record.clone(), dir).and_then(|()| download(&episode.url, &path, control, progress));
            match result {
                Ok(true) => {
                    summary.downloaded += 1;
                    rep.send(Msg::Downloaded(format!("{}: downloaded {file_name}.", podcast.title)));
                }
                Ok(false) => {
                    summary.stopped = true;
                    return;
                }
                Err(e) => {
                    log::warn!("Could not download {} ({}): {e:#}", path.display(), episode.url);
                    summary.failed += 1;
                    let text = t!(
                        "failed-episode",
                        podcast = podcast.title.as_str(),
                        file = file_name.as_str(),
                        title = episode.title.as_str(),
                        reason = sentence(&e),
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
    let pieces = fetch_in_background(url, None);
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
        let mut sentences = vec![t!(
            "estimate-episodes",
            episodes = self.episodes,
            skipped = self.skipped,
            exact = yes_no(self.sized == self.episodes),
            size = size(self.bytes),
        )];
        if self.failed_feeds > 0 {
            sentences.push(t!("estimate-feeds", feeds = self.failed_feeds));
        }
        sentences.push(match self.seconds {
            Some(seconds) => t!("estimate-time", time = duration(seconds)),
            None => t!("estimate-time-unknown"),
        });
        sentences.push(t!("estimate-question"));
        sentences.join(" ")
    }
}

/// A number of bytes in the units people know, as file managers show them.
pub fn size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        t!("size-gigabytes", size = format!("{:.1}", b / 1e9).replace('.', &t!("decimal-separator")))
    } else if b >= 1e6 {
        t!("size-megabytes", size = format!("{:.0}", b / 1e6))
    } else {
        t!("size-small")
    }
}

/// A rough length of time, in words.
pub fn duration(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as u64;
    match minutes {
        0 => t!("time-under-a-minute"),
        1..60 => t!("time-minutes", minutes = minutes),
        60..2880 => {
            // To the nearest quarter of an hour, as nobody needs it closer.
            let quarters = (seconds / 900.0).round() as u64;
            t!("time-hours", hours = quarters / 4, quarters = quarters % 4)
        }
        _ => t!("time-days", days = (seconds / 86400.0).round() as u64),
    }
}

/// Tells the window that something failed, and keeps it for the download record.
fn failed(rep: &Reporter, summary: &mut Summary, text: String) {
    summary.failures.push(text.clone());
    rep.send(Msg::Failed(text));
}

/// Downloads `url` to `path`. Returns `false` if stopped first, leaving nothing behind.
///
/// A server can hang up on a download that is paused for long. So if it fails
/// after being paused, it is asked for again, carrying on from the same place if
/// the server can.
fn download(url: &str, path: &Path, control: &Control, progress: impl Fn(Option<f32>)) -> anyhow::Result<bool> {
    let parsed = url::Url::parse(url).with_context(|| t!("error-episode-address"))?;
    anyhow::ensure!(matches!(parsed.scheme(), "http" | "https"), t!("error-episode-address"));
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);

    let mut partial = Partial::default();
    let result = loop {
        // Waits if paused, so that only a pause from here on counts.
        if control.should_stop() {
            break Ok(false);
        }
        let pauses = control.pauses.load(Ordering::SeqCst);
        match download_rest(url, &part, &mut partial, control, &progress) {
            Err(e) if control.pauses.load(Ordering::SeqCst) != pauses => {
                log::info!("Asking for {} again, as it was paused and then failed: {e:#}", path.display());
            }
            result => break result,
        }
    };
    let made = partial.file.is_some();
    drop(partial);
    let result = match result {
        Ok(true) => std::fs::rename(&part, path)
            .map(|()| true)
            .with_context(|| t!("error-path-not-saved", path = path.display().to_string())),
        other => other,
    };
    if made && !matches!(result, Ok(true)) {
        let _ = std::fs::remove_file(&part);
    }
    result
}

/// What has been downloaded of an episode so far.
#[derive(Default)]
struct Partial {
    /// The `.part` file, once the server has answered.
    file: Option<std::fs::File>,
    got: u64,
    /// What the server said identifies this version of the file, if anything.
    version: Option<String>,
}

/// Downloads what `partial` doesn't have yet into `part`. Returns `false` if stopped first.
fn download_rest(
    url: &str,
    part: &Path,
    partial: &mut Partial,
    control: &Control,
    progress: &impl Fn(Option<f32>),
) -> anyhow::Result<bool> {
    // Without a version to go by, the file may have changed, so it starts again.
    let resume = partial.version.clone().filter(|_| partial.got > 0).map(|version| Resume { at: partial.got, version });
    let pieces = fetch_in_background(url, resume);
    let started = match wait(&pieces, control, STALL) {
        Wait::Got(Piece::Started(started)) => started,
        Wait::Got(Piece::Failed(e)) => return Err(e),
        Wait::Got(_) | Wait::Gone => anyhow::bail!(t!("error-episode-not-sent")),
        Wait::Silent => anyhow::bail!(t!("error-server-silent")),
        Wait::Stopped => return Ok(false),
    };
    if !started.resumed {
        let file = std::fs::File::create(part)
            .with_context(|| t!("error-path-not-made", path = part.display().to_string()))?;
        *partial = Partial { file: Some(file), got: 0, version: started.version };
    }
    let Partial { file: Some(file), got, .. } = partial else { anyhow::bail!(t!("error-cut-off")) };
    let total = started.total;
    let fraction = |got: u64| total.map(|t| (got as f32 / t as f32).min(1.0));
    let mut last_report = Instant::now();
    progress(fraction(*got));
    loop {
        let data = match wait(&pieces, control, STALL) {
            Wait::Got(Piece::Data(data)) => data,
            Wait::Got(Piece::Done) => break,
            Wait::Got(Piece::Failed(e)) => return Err(e),
            Wait::Got(Piece::Started(_)) | Wait::Gone => anyhow::bail!(t!("error-cut-off")),
            Wait::Silent => anyhow::bail!(t!("error-server-stopped")),
            Wait::Stopped => return Ok(false),
        };
        file.write_all(&data).with_context(|| t!("error-disk"))?;
        *got += data.len() as u64;
        if last_report.elapsed() > Duration::from_millis(250) {
            last_report = Instant::now();
            progress(fraction(*got));
        }
    }
    anyhow::ensure!(*got > 0, t!("error-empty-file"));
    if let Some(total) = total {
        anyhow::ensure!(*got >= total, t!("error-cut-off"));
    }
    file.sync_all().with_context(|| t!("error-file-not-written"))?;
    Ok(true)
}

/// How long a server may send nothing before an episode is given up on.
const STALL: Duration = if cfg!(test) { Duration::from_secs(2) } else { Duration::from_secs(60) };

/// How long a feed may take to download in all.
const FEED_LIMIT: Duration = Duration::from_secs(10 * 60);

/// What a download running on a thread of its own sends back.
enum Piece {
    /// The server has answered.
    Started(Started),
    Data(Vec<u8>),
    /// All of it has come.
    Done,
    Failed(anyhow::Error),
}

/// What a server says before it sends a file.
struct Started {
    /// The whole file's size, if it gave one.
    total: Option<u64>,
    /// Only the rest of the file is coming, as was asked.
    resumed: bool,
    version: Option<String>,
}

/// Where to carry on from in a file, if it is still the same version.
struct Resume {
    at: u64,
    version: String,
}

/// Downloads `url` on a thread of its own, sending back what comes. Waiting
/// on the network happens there, so a slow or silent server never holds up
/// Stop. The thread ends when the download does or the receiver is dropped.
fn fetch_in_background(url: &str, resume: Option<Resume>) -> Receiver<Piece> {
    // A few pieces ahead at most, so a slow disk doesn't fill the memory.
    let (tx, rx) = sync_channel(4);
    let url = url.to_owned();
    std::thread::spawn(move || {
        if let Err(e) = fetch_pieces(&url, resume, &tx) {
            let _ = tx.send(Piece::Failed(e));
        }
    });
    rx
}

/// Sends what comes from `url` to `tx`, until it ends or nobody is listening.
fn fetch_pieces(url: &str, resume: Option<Resume>, tx: &SyncSender<Piece>) -> anyhow::Result<()> {
    let mut request = feed::agent().get(url);
    if let Some(Resume { at, version }) = &resume {
        // A server whose file has changed sends all of it instead.
        request = request.header("Range", format!("bytes={at}-")).header("If-Range", version);
    }
    let reply = request.call().with_context(|| t!("error-episode-not-sent"))?;
    let header = |name: &str| reply.headers().get(name).and_then(|v| v.to_str().ok());
    let resumed_at = if reply.status().as_u16() == 206 {
        let at = resume.map_or(0, |r| r.at);
        let right_place = header("content-range").is_some_and(|r| r.starts_with(&format!("bytes {at}-")));
        anyhow::ensure!(right_place, t!("error-cut-off"));
        at
    } else {
        0
    };
    // A weak ETag, W/"...", doesn't promise that every byte is the same.
    let version = header("etag").filter(|tag| tag.starts_with('"')).or(header("last-modified")).map(str::to_owned);
    let html = reply
        .body()
        .mime_type()
        .is_some_and(|m| ["text/html", "application/xhtml+xml"].iter().any(|page| m.eq_ignore_ascii_case(page)));
    let total = reply.body().content_length().filter(|n| *n > 0).map(|n| n + resumed_at);
    let resumed = resumed_at > 0;
    if tx.send(Piece::Started(Started { total, resumed, version })).is_err() {
        return Ok(());
    }
    let mut reader = reply.into_body().into_with_config().limit(u64::MAX).reader();
    let mut first = !resumed;
    loop {
        let mut buffer = vec![0u8; 256 * 1024];
        let read = reader.read(&mut buffer).with_context(|| t!("error-cut-off"))?;
        if read == 0 {
            let _ = tx.send(Piece::Done);
            return Ok(());
        }
        buffer.truncate(read);
        if std::mem::take(&mut first) {
            anyhow::ensure!(!is_web_page(&buffer, html), t!("error-web-page"));
        }
        if tx.send(Piece::Data(buffer)).is_err() {
            return Ok(());
        }
    }
}

/// Whether a file that starts with `start` is a web page, such as a Wi-Fi
/// network's login page or a host's "not found", sent in place of an episode.
/// `html` is whether the server calls it one. That alone doesn't settle it, as
/// some servers give the wrong type for audio, which never starts with `<`.
fn is_web_page(start: &[u8], html: bool) -> bool {
    let start = start.strip_prefix(b"\xef\xbb\xbf").unwrap_or(start).trim_ascii_start();
    let begins = |tag: &[u8]| start.get(..tag.len()).is_some_and(|s| s.eq_ignore_ascii_case(tag));
    begins(b"<!doctype html") || begins(b"<html") || (html && begins(b"<"))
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
        Wait::Silent => Some(Err(anyhow::anyhow!(t!("error-feed-slow")))),
        Wait::Gone => Some(Err(anyhow::anyhow!(t!("error-feed-crashed")))),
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
    use crate::feed::Episode;

    fn everything(podcast: Saved) -> Order {
        Order { podcast, choice: Choice::All }
    }

    fn records() -> Records {
        crate::library::Library::in_memory().unwrap().records().unwrap()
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
        let episode =
            |length| Episode { title: String::new(), url: String::new(), guid: None, mime: None, date: None, length };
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
            since: None,
        };
        let control = Control::default();
        control.request_stop();
        let (tx, _rx) = std::sync::mpsc::channel();
        let rep = Reporter::new(tx, egui::Context::default());

        let summary = run(&rep, &control, &records(), &[everything(podcast)], dir.path(), Scheme::DateTime);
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
        let podcast = Saved {
            id: 1,
            title: "Show".into(),
            feed_url: stalling_server(),
            folder: "Show".into(),
            selected: true,
            since: None,
        };
        let (tx, _rx) = std::sync::mpsc::channel();
        let control = Arc::new(Control::default());
        start(
            &Reporter::new(tx, egui::Context::default()),
            control.clone(),
            records(),
            vec![everything(podcast)],
            dir.path().to_owned(),
            Scheme::DateTime,
        );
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
            since: None,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let rep = Reporter::new(tx, egui::Context::default());
        let control = Arc::new(Control::default());
        let running = {
            let control = control.clone();
            std::thread::spawn(move || {
                run(&rep, &control, &records(), &[everything(podcast)], &folder, Scheme::DateTime)
            })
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

    /// A server that hangs up part of the way through the first time it is asked
    /// for a file, then does as `again` says with the headers it is sent.
    /// Returns the file's address.
    fn server_that_hangs_up(version: &'static str, again: fn(&str) -> Vec<u8>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/episode.mp3", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for (number, mut stream) in listener.incoming().flatten().enumerate() {
                let mut request = [0u8; 4096];
                let read = stream.read(&mut request).unwrap_or(0);
                if number == 0 {
                    let head = format!("HTTP/1.1 200 OK\r\n{version}Content-Length: 10\r\n\r\n01234");
                    let _ = stream.write_all(head.as_bytes());
                    std::thread::sleep(Duration::from_millis(600));
                } else {
                    let _ = stream.write_all(&again(&String::from_utf8_lossy(&request[..read]).to_ascii_lowercase()));
                }
            }
        });
        address
    }

    /// Downloads `address`, pausing after 200 ms for a second. Returns the file.
    fn download_with_a_pause(address: &str) -> anyhow::Result<String> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.mp3");
        let control = Arc::new(Control::default());
        let pauser = control.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            pauser.set_paused(true);
            std::thread::sleep(Duration::from_secs(1));
            pauser.set_paused(false);
        });
        let result = download(address, &path, &control, |_| {});
        assert!(!dir.path().join("x.mp3.part").exists());
        result.map(|done| {
            assert!(done);
            std::fs::read_to_string(&path).unwrap()
        })
    }

    #[test]
    fn a_download_cut_off_while_paused_carries_on_from_the_same_place() {
        let address = server_that_hangs_up("ETag: \"v1\"\r\n", |request| {
            assert!(request.contains("range: bytes=5-\r\n") && request.contains("if-range: \"v1\"\r\n"), "{request}");
            b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 5-9/10\r\nContent-Length: 5\r\n\r\n56789".to_vec()
        });
        assert_eq!(download_with_a_pause(&address).unwrap(), "0123456789");
    }

    #[test]
    fn a_download_cut_off_while_paused_starts_again_if_it_must() {
        // The file has changed since, so the server sends all of it.
        let whole = |_: &str| b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nnew".to_vec();
        assert_eq!(download_with_a_pause(&server_that_hangs_up("ETag: \"v1\"\r\n", whole)).unwrap(), "new");
        // Nothing says which version it was, so the rest isn't asked for.
        let address = server_that_hangs_up("", |request| {
            assert!(!request.contains("range:"), "{request}");
            b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nnew".to_vec()
        });
        assert_eq!(download_with_a_pause(&address).unwrap(), "new");
    }

    #[test]
    fn a_download_cut_off_without_a_pause_fails() {
        let address = server_that_hangs_up("ETag: \"v1\"\r\n", |_| panic!("asked again"));
        let dir = tempfile::tempdir().unwrap();
        let error = download(&address, &dir.path().join("x.mp3"), &Control::default(), |_| {}).unwrap_err();
        assert!(error.to_string().starts_with("the download was cut off"), "{error:#}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "the .part file is removed");
    }

    #[test]
    fn a_download_that_cant_be_renamed_leaves_no_part_file() {
        let address = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let address = format!("http://{}/episode.mp3", listener.local_addr().unwrap());
            std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = stream.read(&mut [0u8; 4096]);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc");
            });
            address
        };
        let dir = tempfile::tempdir().unwrap();
        // A folder that isn't empty is where the episode should go.
        let path = dir.path().join("x.mp3");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("inside"), b"x").unwrap();
        let error = download(&address, &path, &Control::default(), |_| {}).unwrap_err();
        assert!(error.to_string().ends_with("x.mp3 could not be saved"), "{error:#}");
        assert!(!dir.path().join("x.mp3.part").exists());
    }

    #[test]
    fn a_web_page_isnt_an_episode() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/episode.mp3", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let _ = stream.read(&mut [0u8; 4096]);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 15\r\n\r\n<p>Log in</p>\r\n",
                );
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let error = download(&address, &dir.path().join("x.mp3"), &Control::default(), |_| {}).unwrap_err();
        assert_eq!(error.to_string(), "the server sent a web page instead of the episode");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);

        assert!(is_web_page(b"\xef\xbb\xbf\n<!DOCTYPE HTML><html>", false), "whatever its type");
        assert!(!is_web_page(b"ID3\x04", true), "audio with the wrong type");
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
