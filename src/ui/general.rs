//! The General tab: choose an OPML file to add its podcasts, and a folder, tick
//! the podcasts wanted, then download every episode of each.

use std::path::PathBuf;
use std::sync::Arc;

use egui::Ui;

use super::widgets::{RowButton, button_row, full_checkbox, heading, path_field, progress_bar, stable_scope};
use super::{App, Tab, shortcuts};
use crate::download::{self, Control, Estimate, Summary, plural};
use crate::library::Added;
use crate::opml;
use crate::settings::Settings;
use crate::worker;

/// Everything the General tab keeps.
pub(super) struct GeneralState {
    opml_input: String,
    pub(super) folder_input: String,
    /// Downloading, and how to pause or stop it.
    pub(super) job: Option<Arc<Control>>,
    pub(super) paused: bool,
    /// How far through, and the progress bar's text.
    pub(super) progress: (f32, String),
}

impl GeneralState {
    pub(super) fn new(settings: &Settings) -> Self {
        Self {
            opml_input: settings.opml_path.as_deref().map(|p| p.display().to_string()).unwrap_or_default(),
            folder_input: settings.download_dir.display().to_string(),
            job: None,
            paused: false,
            progress: (0.0, String::new()),
        }
    }
}

/// The buttons on the line that controls downloading.
#[derive(Clone, Copy)]
enum Action {
    Download,
    Pause,
    Stop,
}

impl App {
    pub(super) fn choose_opml(&mut self) {
        let chosen = self.ask().pick_file("Choose an OPML file of podcast feeds", "OPML files", &["opml", "xml"]);
        if let Some(path) = chosen {
            self.open_opml(path);
        }
    }

    pub(super) fn open_opml(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        self.general.opml_input = path.display().to_string();
        if self.general.job.is_some() {
            return self.set_error("Podcasts are being downloaded. Stop first, then choose another OPML file.");
        }
        let added = match opml::read(&path).and_then(|podcasts| self.library.add(&podcasts)) {
            Ok(added) => added,
            Err(e) => return self.set_error(worker::sentence(&e)),
        };
        self.settings.opml_path = Some(path.clone());
        let saved = self.save_settings();
        self.reload_podcasts();
        let name = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into());
        let done = added_sentence(&name, added);
        match saved {
            Ok(()) => self.set_success(done),
            Err(problem) => self.set_error(format!("{done} {problem}")),
        }
    }

    pub(super) fn set_folder(&mut self, dir: PathBuf) {
        if self.general.job.is_some() {
            self.general.folder_input = self.settings.download_dir.display().to_string();
            return self.set_error("Podcasts are being downloaded. Stop first, then choose another folder.");
        }
        if dir.as_os_str().is_empty() {
            return self.set_error("Type the path of a folder first.");
        }
        let dir = std::path::absolute(&dir).unwrap_or(dir);
        self.general.folder_input = dir.display().to_string();
        self.settings.download_dir = dir.clone();
        let done = format!("Episodes will be downloaded into {}.", dir.display());
        match self.save_settings() {
            Ok(()) => self.set_success(done),
            Err(problem) => self.set_error(format!("{done} {problem}")),
        }
    }

    pub(super) fn choose_folder(&mut self) {
        if let Some(dir) = self.ask().pick_folder("Choose the folder to download episodes into") {
            self.set_folder(dir);
        }
    }

    pub(super) fn download_all(&mut self) {
        if self.general.job.is_some() {
            return self.set_error("Podcasts are already being downloaded.");
        }
        // An OPML file whose path was typed without pressing Enter is opened
        // first. The one already open isn't read again, so that a podcast
        // removed on the Podcasts tab doesn't come back.
        let typed = PathBuf::from(self.general.opml_input.trim());
        if !typed.as_os_str().is_empty() {
            let typed = std::path::absolute(&typed).unwrap_or(typed);
            if self.settings.opml_path.as_ref() != Some(&typed) {
                self.open_opml(typed);
                if self.status.error {
                    return;
                }
            }
        }
        if self.podcasts.is_empty() {
            return self.set_error("Choose an OPML file of podcast feeds first.");
        }
        let ticked: Vec<_> = self.podcasts.iter().filter(|p| p.selected).cloned().collect();
        if ticked.is_empty() {
            return self.set_error("No podcasts are ticked. Tick the ones to download first.");
        }
        let folder = PathBuf::from(self.general.folder_input.trim());
        if folder.as_os_str().is_empty() {
            return self.set_error("Choose the folder to download episodes into first.");
        }
        let folder = std::path::absolute(&folder).unwrap_or(folder);
        self.general.folder_input = folder.display().to_string();
        if folder != self.settings.download_dir {
            self.settings.download_dir = folder.clone();
            // The downloads' own messages would replace the error at once, so
            // it is said first. Pressed again, the folder is already in use.
            if let Err(problem) = self.save_settings() {
                return self.set_error(format!(
                    "{problem} Press Download All again to download into {} anyway.",
                    folder.display()
                ));
            }
        }
        if let Err(e) = std::fs::create_dir_all(&folder) {
            return self.set_error(format!("The folder {} could not be made: {e}.", folder.display()));
        }
        let records = match self.library.records() {
            Ok(records) => records,
            Err(e) => return self.set_error(worker::sentence(&e)),
        };
        let control = Arc::new(Control::default());
        self.general.job = Some(control.clone());
        self.general.paused = false;
        self.general.progress = (0.0, String::new());
        self.set_info(format!(
            "Reading the feeds of {} to see what there is to download.",
            plural(ticked.len(), "podcast")
        ));
        download::start(&self.rep, control, records, ticked, folder, self.settings.naming);
    }

    /// Every feed has been read: says what there is to download and how long
    /// it is likely to take, and asks whether to go ahead.
    pub(super) fn confirm_download(&mut self, estimate: &Estimate) {
        let Some(control) = self.general.job.clone() else { return };
        // Stopped after the estimate was sent: the downloads end without an answer.
        if control.is_stopping() {
            return;
        }
        let go = self.ask().confirm("Download podcasts?", &estimate.question());
        control.answer(go);
        if go {
            self.set_info(format!(
                "Downloading {} into {}. Press Escape to stop.",
                plural(estimate.episodes, "episode"),
                self.settings.download_dir.display()
            ));
        }
    }

    pub(super) fn toggle_pause(&mut self) {
        let Some(control) = &self.general.job else {
            return self.set_error("Nothing is being downloaded.");
        };
        let paused = !self.general.paused;
        control.set_paused(paused);
        self.general.paused = paused;
        self.set_info(if paused { "Paused." } else { "Resumed." });
    }

    pub(super) fn stop(&mut self) {
        match &self.general.job {
            Some(control) => {
                control.request_stop();
                self.general.paused = false;
                self.set_info("Stopping.");
            }
            None => self.set_info("Nothing is being downloaded."),
        }
    }

    /// Escape is easy to press by accident, so it asks before stopping. The
    /// Stop button, which has to be meant, stops straight away.
    pub(super) fn confirm_stop(&mut self) {
        if self.general.job.is_none() {
            return;
        }
        if self.ask().confirm("Stop downloading?", "Do you want to stop downloading podcasts?") {
            self.stop();
        } else {
            self.set_info("Still downloading.");
        }
    }

    pub(super) fn downloads_finished(&mut self, summary: &Summary) {
        self.general.job = None;
        self.general.paused = false;
        if self.tab == Tab::Playback {
            self.refresh_episodes();
        }
        if summary.declined {
            self.general.progress = (0.0, String::new());
            if summary.failed_feeds > 0 {
                // The download record only has runs that started.
                return self.set_error(format!(
                    "Nothing was downloaded. {} could not be read. The debug log, named on the Settings tab, says \
                     which.",
                    plural(summary.failed_feeds, "feed")
                ));
            }
            return self.set_info("Nothing was downloaded.");
        }
        let mut text = summary.sentence();
        let mut unrecorded = false;
        if let Some(path) = &self.output_log
            && let Err(e) = crate::output_log::append(path, summary, std::time::SystemTime::now())
        {
            log::warn!("Could not add to {}: {e}", path.display());
            text.push_str(&format!(" The download record could not be written: {e}."));
            unrecorded = true;
        }
        let failed = !summary.stopped && summary.failed + summary.failed_feeds > 0;
        if failed {
            // Without the record, the debug log is the only place that says.
            let which = if unrecorded { "debug log" } else { "download record" };
            text.push_str(&format!(" The {which}, named on the Settings tab, says which."));
        }
        if summary.stopped {
            self.general.progress = (0.0, String::new());
        }
        // A box rather than a success or failure sound, so the result is
        // there to read until it is dismissed. It plays the alert sound.
        let problem = failed || unrecorded;
        let title = match () {
            _ if summary.stopped => "Downloads stopped",
            _ if problem => "Downloads finished, with problems",
            _ => "Downloads finished",
        };
        self.announce(text.clone(), problem);
        self.ask().tell(title, &text, problem);
    }

    /// A full-width progress bar. Screen readers get it as a progress indicator
    /// named "Progress", with a description of what is happening as its value.
    fn progress_bar(&self, ui: &mut Ui) {
        let (fraction, detail) = &self.general.progress;
        let text = match &self.general.job {
            Some(_) if self.general.paused => "Paused".to_owned(),
            Some(_) if detail.is_empty() => "Starting".to_owned(),
            Some(_) => detail.clone(),
            None if *fraction >= 1.0 => "Finished".to_owned(),
            None => "Nothing is happening".to_owned(),
        };
        progress_bar(ui, "progress", "Progress", Some(*fraction), &text);
    }

    pub(super) fn show_general(&mut self, ui: &mut Ui) {
        heading(ui, "General", 2);

        let opml = path_field(
            ui,
            "OPML file of podcast feeds. Type its path and press Enter, or use the button to choose it.",
            "opml_path",
            &mut self.general.opml_input,
            "Choose an OPML file",
            Some(&shortcuts::OPEN),
        );
        if opml.entered {
            let typed = self.general.opml_input.trim().to_owned();
            if typed.is_empty() {
                self.set_error("Type the path of an OPML file first.");
            } else {
                self.open_opml(PathBuf::from(typed));
            }
        }
        if opml.choose {
            self.choose_opml();
        }

        let folder = path_field(
            ui,
            "Folder to download episodes into. Each podcast gets a folder of its own inside it. Type its path and \
             press Enter, or use the button to choose it.",
            "download_dir",
            &mut self.general.folder_input,
            "Choose a folder",
            None,
        );
        if folder.entered {
            let typed = PathBuf::from(self.general.folder_input.trim());
            self.set_folder(typed);
        }
        if folder.choose {
            self.choose_folder();
        }

        let pause_label = if self.general.paused { "Resume" } else { "Pause" };
        let pressed = button_row(
            ui,
            &[
                RowButton {
                    action: Action::Download,
                    salt: "download",
                    text: "Download All",
                    shortcut: Some(&shortcuts::DOWNLOAD),
                },
                RowButton {
                    action: Action::Pause,
                    salt: "pause",
                    text: pause_label,
                    shortcut: Some(&shortcuts::PAUSE),
                },
                RowButton { action: Action::Stop, salt: "stop", text: "Stop", shortcut: Some(&shortcuts::STOP) },
            ],
        );
        match pressed {
            Some(Action::Download) => self.download_all(),
            Some(Action::Pause) => self.toggle_pause(),
            Some(Action::Stop) => self.stop(),
            None => {}
        }
        self.progress_bar(ui);

        self.podcast_checkboxes(ui);
    }

    /// A checkbox for each podcast, ticked to be downloaded. A change is saved
    /// straight away, and counts from the next Download All.
    fn podcast_checkboxes(&mut self, ui: &mut Ui) {
        heading(ui, "Podcasts to Download", 3);
        if self.podcasts.is_empty() {
            ui.label("None yet. Choose an OPML file to add the podcasts in it.");
            return;
        }
        let mut changed = None;
        stable_scope(ui, "podcast_checkboxes", |ui| {
            for podcast in &self.podcasts {
                let mut selected = podcast.selected;
                // Each keeps its identity, and so the focus, when others are removed.
                let name = self.podcast_name(podcast);
                if full_checkbox(ui, &format!("podcast {}", podcast.id), &mut selected, &name).changed() {
                    changed = Some((podcast.id, selected));
                }
            }
        });
        if let Some((id, selected)) = changed {
            match self.library.set_selected(id, selected) {
                Ok(()) => {
                    if let Some(podcast) = self.podcasts.iter_mut().find(|p| p.id == id) {
                        podcast.selected = selected;
                    }
                }
                Err(e) => {
                    log::error!("Could not save whether podcast {id} is ticked: {e:#}");
                    self.set_error(format!("That change could not be saved: {e:#}."));
                }
            }
        }
    }
}

/// The status bar's words for an OPML file whose podcasts have been added.
fn added_sentence(name: &str, added: Added) -> String {
    let listed = plural(added.listed, "podcast");
    let next = "Press Download All to download the ticked ones.";
    match added.new {
        0 => format!("{name} lists {listed}, already in your podcasts."),
        new if new == added.listed => format!("{name} lists {listed}, now added to your podcasts. {next}"),
        new => format!("{name} lists {listed}, {new} of them new, now added to your podcasts. {next}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_many_podcasts_were_new() {
        let said = |new, listed| added_sentence("feeds.opml", Added { new, listed });
        assert_eq!(said(0, 1), "feeds.opml lists 1 podcast, already in your podcasts.");
        assert_eq!(
            said(2, 2),
            "feeds.opml lists 2 podcasts, now added to your podcasts. Press Download All to download the ticked ones."
        );
        assert_eq!(
            said(1, 3),
            "feeds.opml lists 3 podcasts, 1 of them new, now added to your podcasts. Press Download All to download \
             the ticked ones."
        );
    }
}
