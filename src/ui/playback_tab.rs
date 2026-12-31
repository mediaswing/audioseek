//! The Playback tab: choose a downloaded episode, then play it, pause it, stop
//! it, or move back and forward in it. It carries on playing on other tabs.

use std::path::{Path, PathBuf};
use std::time::Duration;

use egui::Ui;

use super::widgets::{RowButton, button_row, dropdown, heading};
use super::{App, Tab};
use crate::download::plural;
use crate::library::Library;
use crate::player::{PastEnd, is_audio};
use crate::worker;

/// How far Back and Forward move.
const BACK: Duration = Duration::from_secs(10);
const FORWARD: Duration = Duration::from_secs(30);

/// How often the window looks at how far the episode has got.
const REFRESH: Duration = Duration::from_millis(500);

/// What the Playback tab keeps.
#[derive(Default)]
pub(super) struct PlaybackState {
    /// The podcast chosen, by its id in the database.
    podcast: Option<i64>,
    /// Its downloaded episodes, newest first, and their names for the dropdown.
    episodes: Vec<Listed>,
    names: Vec<String>,
    /// The episode chosen, in `episodes`.
    selected: usize,
    /// The episode playing or paused, which may not be the one chosen.
    pub(super) playing: Option<Playing>,
}

/// The file of a downloaded episode.
#[derive(Clone)]
pub(super) struct Listed {
    /// Its id in the record of downloaded episodes, if it is there.
    id: Option<i64>,
    path: PathBuf,
}

impl Listed {
    /// Whether both are the same episode, even if its file has been renamed.
    fn is(&self, other: &Self) -> bool {
        self.path == other.path || (self.id.is_some() && self.id == other.id)
    }
}

/// An episode that is playing or paused.
pub(super) struct Playing {
    file: Listed,
    name: String,
    total: Option<Duration>,
    pub(super) paused: bool,
    /// The output device went while it was playing, so it is paused here until
    /// Play opens the device again.
    interrupted: Option<Duration>,
}

#[derive(Clone, Copy)]
enum Action {
    Play,
    Pause,
    Stop,
    Back,
    Forward,
}

impl App {
    /// Looks again at which episodes of the chosen podcast are downloaded,
    /// keeping the one chosen if it is still there.
    pub(super) fn refresh_episodes(&mut self) {
        let podcast = self.podcasts.iter().find(|p| Some(p.id) == self.playback.podcast).or(self.podcasts.first());
        let found =
            podcast.map(|p| downloaded(&self.library, &self.settings.download_dir.join(&p.folder))).unwrap_or_default();
        let id = podcast.map(|p| p.id);
        let state = &mut self.playback;
        let before = state.episodes.get(state.selected).cloned();
        state.podcast = id;
        (state.episodes, state.names) = found.into_iter().unzip();
        state.selected = before.and_then(|b| state.episodes.iter().position(|e| e.is(&b))).unwrap_or(0);
    }

    /// Where an episode's file is now. Download All may have renamed it since
    /// it was listed or began playing.
    fn locate(&self, file: &Listed) -> PathBuf {
        if !file.path.exists()
            && let Some(id) = file.id
        {
            match self.library.file_of(id) {
                Ok(Some(path)) => return path,
                Ok(None) => {}
                Err(e) => log::warn!("Could not look up where {} is now: {e:#}", file.path.display()),
            }
        }
        file.path.clone()
    }

    fn play(&mut self) {
        let Some(mut file) = self.playback.episodes.get(self.playback.selected).cloned() else {
            return self.set_error("There is no episode to play. Download some on the General tab first.");
        };
        let mut from = Duration::ZERO;
        if let Some(playing) = &mut self.playback.playing
            && playing.file.is(&file)
        {
            if !playing.paused {
                let text = format!("{} is already playing.", playing.name);
                return self.set_info(text);
            }
            match playing.interrupted {
                Some(place) => from = place,
                None => {
                    playing.paused = false;
                    let text = format!("Playing {}.", playing.name);
                    self.audio.set_paused(false);
                    return self.set_info(text);
                }
            }
        }
        let name = self.playback.names[self.playback.selected].clone();
        file.path = self.locate(&file);
        match self.audio.open(&file.path, from, false) {
            Ok(total) => {
                self.set_info(format!("Playing {name}."));
                self.playback.playing = Some(Playing { file, name, total, paused: false, interrupted: None });
            }
            // Moved forward past it while the output device was gone.
            Err(e) if e.is::<PastEnd>() => self.playback_finished(),
            Err(e) => {
                log::warn!("Could not play {}: {e:#}", file.path.display());
                // It may have been deleted since the list was made.
                self.refresh_episodes();
                self.set_error(format!("{name} could not be played. {}", worker::sentence(&e)));
            }
        }
    }

    fn pause_playback(&mut self) {
        let Some(playing) = &mut self.playback.playing else { return self.nothing_playing() };
        if playing.paused {
            return self.set_info("Already paused. Press Play to carry on.");
        }
        playing.paused = true;
        self.audio.set_paused(true);
        let place = clock(self.audio.position());
        self.set_info(format!("Paused at {place}."));
    }

    fn stop_playback(&mut self) {
        let Some(playing) = self.playback.playing.take() else { return self.nothing_playing() };
        self.audio.close();
        self.set_info(format!("Stopped {}.", playing.name));
    }

    fn nothing_playing(&mut self) {
        self.set_error("Nothing is playing. Choose an episode and press Play first.");
    }

    /// Moves back or forward. Going past the start goes to the start, and going
    /// past the end finishes the episode. Only the file itself settles where
    /// the end is, as the length it claims can be wrong.
    fn skip(&mut self, forward: bool) {
        let Some(playing) = &self.playback.playing else { return self.nothing_playing() };
        let (paused, interrupted) = (playing.paused, playing.interrupted);
        let now = interrupted.unwrap_or_else(|| self.audio.position());
        let to = if forward { now + FORWARD } else { now.saturating_sub(BACK) };
        if interrupted.is_none() {
            let path = self.locate(&playing.file);
            match self.audio.open(&path, to, paused) {
                Ok(_) => {}
                Err(e) if forward && e.is::<PastEnd>() => return self.playback_finished(),
                Err(e) => {
                    log::warn!("Could not move to {} in {}: {e:#}", clock(to), path.display());
                    return self.set_error(format!("Could not move from {}. {}", clock(now), worker::sentence(&e)));
                }
            }
        } else if let Some(playing) = &mut self.playback.playing {
            playing.interrupted = Some(to);
        }
        let direction = if forward { "Forward" } else { "Back" };
        self.set_info(format!("{direction} to {}.", clock(to)));
    }

    fn playback_finished(&mut self) {
        self.audio.close();
        if let Some(playing) = self.playback.playing.take() {
            self.set_info(format!("Finished playing {}.", playing.name));
        }
    }

    /// Notices when the episode ends or the output device goes. Runs once a
    /// frame, whichever tab is showing, and has the window drawn often enough
    /// to notice and to keep the time shown up to date.
    pub(super) fn watch_playback(&mut self, ctx: &egui::Context) {
        let Some(playing) = &mut self.playback.playing else { return };
        if playing.interrupted.is_some() {
            return;
        }
        if self.audio.lost() {
            playing.paused = true;
            playing.interrupted = Some(self.audio.position());
            self.audio.close();
            return self.set_error("Paused, because the audio output device stopped working. Press Play to carry on.");
        }
        if self.audio.finished() {
            return self.playback_finished();
        }
        ctx.request_repaint_after(REFRESH);
    }

    /// What is playing and how far it has got. Not a live region, so screen
    /// readers read it when asked rather than talking over the episode.
    fn now_playing(&self) -> String {
        let Some(playing) = &self.playback.playing else { return "Nothing is playing.".to_owned() };
        let state = if playing.paused { "Paused" } else { "Playing" };
        let position = playing.interrupted.unwrap_or_else(|| self.audio.position());
        // The length a file claims can fall short.
        let total = playing.total.filter(|total| *total >= position);
        let of = total.map(|total| format!(" of {}", clock(total))).unwrap_or_default();
        format!("{state}: {}, {}{of}.", playing.name, clock(position))
    }

    pub(super) fn show_playback(&mut self, ui: &mut Ui) {
        heading(ui, Tab::Playback.name(), 2);
        if self.podcasts.is_empty() {
            ui.label("No podcasts yet. Choose an OPML file on the General tab to add the podcasts in it.");
        } else {
            self.episode_dropdowns(ui);
        }
        let button = |action, salt, text| RowButton { action, salt, text, shortcut: None };
        let back = format!("Back {} seconds", BACK.as_secs());
        let forward = format!("Forward {} seconds", FORWARD.as_secs());
        let pressed = button_row(
            ui,
            &[
                button(Action::Play, "playback_play", "Play"),
                button(Action::Pause, "playback_pause", "Pause"),
                button(Action::Stop, "playback_stop", "Stop"),
                button(Action::Back, "playback_back", &back),
                button(Action::Forward, "playback_forward", &forward),
            ],
        );
        match pressed {
            Some(Action::Play) => self.play(),
            Some(Action::Pause) => self.pause_playback(),
            Some(Action::Stop) => self.stop_playback(),
            Some(Action::Back) => self.skip(false),
            Some(Action::Forward) => self.skip(true),
            None => {}
        }
        ui.label(self.now_playing());
    }

    fn episode_dropdowns(&mut self, ui: &mut Ui) {
        let names: Vec<String> = self.podcasts.iter().map(|p| self.podcast_name(p)).collect();
        let mut index = self.podcasts.iter().position(|p| Some(p.id) == self.playback.podcast).unwrap_or(0);
        if dropdown(ui, "playback_podcast", "Podcast", &names, &mut index) {
            self.playback.podcast = Some(self.podcasts[index].id);
            self.refresh_episodes();
            let count = match self.playback.episodes.len() {
                0 => "No episodes".to_owned(),
                count => plural(count, "episode"),
            };
            self.set_info(format!("{count} of {} downloaded.", names[index]));
        }
        if self.playback.episodes.is_empty() {
            ui.label("No episodes of this podcast have been downloaded.");
        } else {
            let state = &mut self.playback;
            dropdown(ui, "playback_episode", "Episode, newest first", &state.names, &mut state.selected);
        }
    }
}

/// The finished downloads in `dir`, a podcast's folder, newest first, each with
/// a name to show. Those not in the record are last, named by their files.
pub(super) fn downloaded(library: &Library, dir: &Path) -> Vec<(Listed, String)> {
    let recorded = library.recorded_in(dir).unwrap_or_else(|e| {
        log::warn!("Could not read the titles of the episodes in {}: {e:#}", dir.display());
        Default::default()
    });
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let record = recorded.get(&file_name);
        // As the downloads do, an empty file isn't counted as an episode.
        let complete = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() > 0);
        if !complete || file_name.starts_with('.') || (record.is_none() && !is_audio(&path)) {
            continue;
        }
        let published = record.and_then(|r| r.published.clone());
        let name = match (record, &published) {
            // The title first, so that typing a letter finds it.
            (Some(r), Some(date)) => format!("{} ({})", r.title, date.split(' ').next().unwrap_or(date)),
            (Some(r), None) => r.title.clone(),
            (None, _) => crate::naming::stem(&file_name).to_owned(),
        };
        found.push((published, Listed { id: record.map(|r| r.id), path }, name));
    }
    found.sort_by(|(date_a, _, name_a), (date_b, _, name_b)| date_b.cmp(date_a).then_with(|| name_a.cmp(name_b)));
    found.into_iter().map(|(_, file, name)| (file, name)).collect()
}

/// A time as `1:05`, or `1:02:05` from an hour up.
fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes}:{seconds:02}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_times_like_a_clock() {
        let said = |seconds| clock(Duration::from_secs(seconds));
        assert_eq!([said(0), said(65), said(3725)], ["0:00", "1:05", "1:02:05"]);
    }
}
