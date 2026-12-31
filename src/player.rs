//! Plays an episode's file through the default output device, for the Playback
//! tab. One episode is open at a time.
//!
//! Moving to another place opens the file again there and swaps it in, rather
//! than using rodio's own `try_seek`. That searches the file on the thread that
//! feeds the device, which can make the sound break up, and it waits for that
//! thread, so the window would freeze for good if the device had gone.
//!
//! The files are read here rather than by rodio's `Decoder`, which believes the
//! length an MP3 file claims, and stops there. It is often wrong: a file with
//! adverts joined on can have the length of its first part only.

use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, bail};
use rodio::cpal::StreamError;
use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, Decoder, DecoderOptions};
use symphonia::core::errors::{Error, SeekErrorKind};
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::probe::Hint;

/// The endings of the files listed on the Playback tab. Not all can be played:
/// pressing Play on one that can't, such as Opus, says so.
const EXTENSIONS: [&str; 11] = ["mp3", "m4a", "m4b", "mp4", "aac", "ogg", "oga", "opus", "flac", "wav", "wma"];

/// Whether a file's name ends like an audio file's.
pub fn is_audio(path: &Path) -> bool {
    path.extension().is_some_and(|ext| EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// The place asked for is after the end of the episode.
#[derive(Debug)]
pub struct PastEnd;

impl std::fmt::Display for PastEnd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("that is after the end")
    }
}

impl std::error::Error for PastEnd {}

/// What plays the episodes, behind a trait so the tests can stand in for it.
pub trait Audio {
    /// Opens `path` at `from`, in place of anything already open, and plays it
    /// unless `paused`. Returns how long the file says the episode is, if it
    /// does, which can be wrong. If it fails, what was open carries on. The
    /// error is [`PastEnd`] if `from` is after the end.
    fn open(&mut self, path: &Path, from: Duration, paused: bool) -> anyhow::Result<Option<Duration>>;
    fn set_paused(&mut self, paused: bool);
    /// Stops, and lets go of the file and the output device.
    fn close(&mut self);
    /// How far into the episode it is.
    fn position(&self) -> Duration;
    /// Whether it has played to the end.
    fn finished(&self) -> bool;
    /// Whether the output device has gone, such as headphones being unplugged.
    fn lost(&self) -> bool;
}

/// The computer's default output device.
#[derive(Default)]
pub struct Speakers {
    open: Option<Open>,
}

struct Open {
    // Before the device, so that it is dropped first.
    player: rodio::Player,
    device: MixerDeviceSink,
    lost: Arc<AtomicBool>,
    /// Where in the episode `player` started.
    from: Duration,
}

impl Audio for Speakers {
    fn open(&mut self, path: &Path, from: Duration, paused: bool) -> anyhow::Result<Option<Duration>> {
        let episode = Episode::open(path, from)?;
        let total = episode.total;
        let working = self.open.as_ref().is_some_and(|open| !open.lost.load(Ordering::Relaxed));
        let new_device = if working { None } else { Some(open_device()?) };
        let before = self.open.take().map(|open| (open.device, open.lost));
        let (device, lost) = new_device.or(before).expect("a device is open or was just opened");
        let player = rodio::Player::connect_new(device.mixer());
        if paused {
            player.pause();
        }
        player.append(episode);
        self.open = Some(Open { player, device, lost, from });
        Ok(total)
    }

    fn set_paused(&mut self, paused: bool) {
        match &self.open {
            Some(open) if paused => open.player.pause(),
            Some(open) => open.player.play(),
            None => {}
        }
    }

    fn close(&mut self) {
        self.open = None;
    }

    fn position(&self) -> Duration {
        self.open.as_ref().map_or(Duration::ZERO, |open| open.from + open.player.get_pos())
    }

    fn finished(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.player.empty())
    }

    fn lost(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.lost.load(Ordering::Relaxed))
    }
}

/// Opens the default output device, with whether it has since gone.
fn open_device() -> anyhow::Result<(MixerDeviceSink, Arc<AtomicBool>)> {
    let lost = Arc::new(AtomicBool::new(false));
    let flag = lost.clone();
    let mut device = DeviceSinkBuilder::from_default_device()
        .and_then(|builder| {
            builder
                .with_error_callback(move |e: StreamError| {
                    log::warn!("The audio output device reported a problem: {e}");
                    // The sound broke up for a moment, but carries on.
                    if !matches!(e, StreamError::BufferUnderrun) {
                        flag.store(true, Ordering::Relaxed);
                    }
                })
                .open_sink_or_fallback()
        })
        .context("no audio output device is available")?;
    device.log_on_drop(false);
    Ok((device, lost))
}

/// The audio in a file, decoded as it is played.
struct Episode {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track: u32,
    /// How long the file says it is.
    total: Option<Duration>,
    /// What was decoded last, with the channels interleaved, and how much of it
    /// has been played.
    samples: Vec<f32>,
    played: usize,
    channels: ChannelCount,
    rate: SampleRate,
}

impl Episode {
    /// Opens the file at `path`, starting `from` into it.
    fn open(path: &Path, from: Duration) -> anyhow::Result<Self> {
        const CANT_PLAY: &str = "the file is damaged, or of a kind this app can't play";
        let file = File::open(path).context("the file could not be opened")?;
        let mut hint = Hint::new();
        if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(extension);
        }
        let stream = MediaSourceStream::new(Box::new(file), Default::default());
        // Gapless playing would leave out everything after the length claimed.
        let options = FormatOptions { enable_gapless: false, ..Default::default() };
        let mut format = symphonia::default::get_probe()
            .format(&hint, stream, &options, &Default::default())
            .context(CANT_PLAY)?
            .format;
        let (track, base, total, decoder) = format
            .tracks()
            .iter()
            .filter(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .find_map(|t| {
                let params = &t.codec_params;
                let decoder = symphonia::default::get_codecs().make(params, &DecoderOptions::default()).ok()?;
                let total = params.time_base.zip(params.n_frames).map(|(base, n)| Duration::from(base.calc_time(n)));
                Some((t.id, params.time_base, total.filter(|t| !t.is_zero()), decoder))
            })
            .context(CANT_PLAY)?;
        // The seek ends at the start of a block of sound, a little early.
        let mut early = Duration::ZERO;
        if !from.is_zero() {
            let to = SeekTo::Time { time: from.into(), track_id: Some(track) };
            let found = match format.seek(SeekMode::Accurate, to) {
                Ok(found) => found,
                Err(Error::SeekError(SeekErrorKind::OutOfRange)) => bail!(PastEnd),
                Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => bail!(PastEnd),
                Err(e) => return Err(e).context("that place in the file could not be found"),
            };
            if let Some(base) = base {
                early = base.calc_time(found.required_ts.saturating_sub(found.actual_ts)).into();
            }
        }
        let mut episode = Self {
            format,
            decoder,
            track,
            total,
            samples: Vec::new(),
            played: 0,
            channels: ChannelCount::MIN,
            rate: SampleRate::MIN,
        };
        // Decodes the first block, which also says how many channels there are.
        loop {
            if !episode.decode() {
                if from.is_zero() {
                    bail!(CANT_PLAY);
                }
                bail!(PastEnd);
            }
            let channels = usize::from(episode.channels.get());
            let extra = (early.as_secs_f64() * f64::from(episode.rate.get())).round() as usize * channels;
            if extra < episode.samples.len() {
                episode.samples.drain(..extra);
                return Ok(episode);
            }
            let block = (episode.samples.len() / channels) as f64 / f64::from(episode.rate.get());
            early = early.saturating_sub(Duration::from_secs_f64(block));
        }
    }

    /// Decodes the next block of sound, passing over any that are damaged.
    /// Returns whether there was one.
    fn decode(&mut self) -> bool {
        loop {
            let Ok(packet) = self.format.next_packet() else { return false };
            if packet.track_id() != self.track {
                continue;
            }
            let decoded = match self.decoder.decode(&packet) {
                Ok(decoded) => decoded,
                Err(Error::DecodeError(_)) => continue,
                Err(_) => return false,
            };
            let spec = *decoded.spec();
            let channels = u16::try_from(spec.channels.count()).ok().and_then(ChannelCount::new);
            let (Some(channels), Some(rate)) = (channels, SampleRate::new(spec.rate)) else { continue };
            if decoded.frames() == 0 {
                continue;
            }
            let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
            buffer.copy_interleaved_ref(decoded);
            self.samples.clear();
            self.samples.extend_from_slice(buffer.samples());
            (self.played, self.channels, self.rate) = (0, channels, rate);
            return true;
        }
    }
}

impl Iterator for Episode {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.played >= self.samples.len() && !self.decode() {
            return None;
        }
        self.played += 1;
        self.samples.get(self.played - 1).copied()
    }
}

impl Source for Episode {
    /// The channels and rate can change from one block to the next, as where
    /// adverts are joined on.
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len())
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/test").join(name)
    }

    /// Checks how much is left to play, in seconds, from what is decoded.
    fn check_left(path: &Path, from: f32, expected: f32) {
        let episode = Episode::open(path, Duration::from_secs_f32(from)).unwrap();
        let each_second = episode.rate.get() as f32 * f32::from(episode.channels.get());
        let left = episode.count() as f32 / each_second;
        assert!((left - expected).abs() < 0.15, "{} from {from} has {left} seconds left", path.display());
    }

    fn error(path: &Path, from: u64) -> anyhow::Error {
        Episode::open(path, Duration::from_secs(from)).err().unwrap()
    }

    /// Each file is a tone of three seconds.
    #[test]
    fn plays_the_usual_kinds_of_episode_from_any_place() {
        for path in [tone("tone.mp3"), tone("tone.m4a")] {
            let total = Episode::open(&path, Duration::ZERO).unwrap().total.unwrap().as_secs_f32();
            assert!((total - 3.0).abs() < 0.15, "{} is {total} seconds long", path.display());
            for from in [0.0, 1.0, 2.0] {
                check_left(&path, from, 3.0 - from);
            }
            assert!(error(&path, 5).is::<PastEnd>(), "{}", path.display());
        }
    }

    /// The first part says how long it is itself, and not the whole file.
    #[test]
    fn plays_all_of_a_file_with_parts_joined_together() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("joined.mp3");
        std::fs::write(&path, std::fs::read(tone("tone.mp3")).unwrap().repeat(3)).unwrap();
        for from in [0.0, 2.0, 5.0, 8.0] {
            check_left(&path, from, 9.0 - from);
        }
        assert!(error(&path, 12).is::<PastEnd>());
    }

    #[test]
    fn a_file_that_isnt_audio_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("episode.mp3");
        std::fs::write(&path, b"not audio").unwrap();
        let error_text = format!("{:#}", error(&path, 0));
        assert!(error_text.starts_with("the file is damaged, or of a kind this app can't play"), "{error_text}");
        let error_text = format!("{:#}", error(&dir.path().join("gone.mp3"), 0));
        assert!(error_text.starts_with("the file could not be opened"), "{error_text}");
    }

    #[test]
    fn knows_audio_files_by_their_names() {
        assert!(is_audio(Path::new("a/05-03-24-14-30.mp3")));
        assert!(is_audio(Path::new("Title.M4A")));
        assert!(!is_audio(Path::new("Title.mp3.part")));
        assert!(!is_audio(Path::new(".DS_Store")));
    }
}
