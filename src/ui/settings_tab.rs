//! The Settings tab. Everything here is saved as soon as it is changed.

use egui::Ui;

use super::widgets::{dropdown, full_checkbox, heading};
use super::{App, appearance};
use crate::naming::Scheme;
use crate::settings::{self, Appearance};

impl App {
    fn appearance_section(&mut self, ui: &mut Ui) {
        heading(ui, "Appearance and Sounds", 3);
        let names: Vec<String> =
            Appearance::ALL.iter().map(|a| format!("{}: {}", a.label(), a.description())).collect();
        let mut index = Appearance::ALL.iter().position(|a| *a == self.settings.appearance).unwrap_or(0);
        if dropdown(ui, "appearance", "Colours and text", &names, &mut index) {
            self.settings.appearance = Appearance::ALL[index];
            appearance::apply(ui.ctx(), self.settings.appearance);
            self.save_settings_then(format!("Using the {} appearance.", self.settings.appearance.label()));
        }
        let mut play = self.settings.play_sounds;
        if full_checkbox(ui, "play_sounds", &mut play, "Play sounds when something works, fails or asks a question")
            .changed()
        {
            self.settings.play_sounds = play;
            self.save_settings_then(if play { "Sounds are on." } else { "Sounds are off." }.to_owned());
        }
    }

    fn naming_section(&mut self, ui: &mut Ui) {
        heading(ui, "Episode Files", 3);
        let names: Vec<String> = Scheme::ALL.iter().map(|s| format!("{}: {}", s.label(), s.example())).collect();
        let mut index = Scheme::ALL.iter().position(|s| *s == self.settings.naming).unwrap_or(0);
        if dropdown(ui, "naming", "Name episodes by", &names, &mut index) {
            self.settings.naming = Scheme::ALL[index];
            // Downloads already going keep the names they started with.
            let when = if self.general.job.is_some() { ", from the next time you download" } else { "" };
            self.save_settings_then(format!(
                "Episodes will be named by {}{when}.",
                self.settings.naming.label().to_lowercase()
            ));
        }
        ui.label("Episodes already downloaded are renamed to match the next time you press Download All.");
    }

    fn where_kept_section(&mut self, ui: &mut Ui) {
        heading(ui, "Where Things Are Kept", 3);
        let settings = match self.store.path() {
            Some(path) => format!("Settings are kept in {}.", path.display()),
            None => "Settings won't be kept after the app closes.".to_owned(),
        };
        ui.label(settings);
        let podcasts = match self.library.path() {
            Some(path) => format!("Your list of podcasts is kept in {}.", path.display()),
            None => "Your list of podcasts won't be kept after the app closes.".to_owned(),
        };
        ui.label(podcasts);
        ui.label(format!("The debug log is {}.", settings::data_dir().join(crate::logging::LOG_FILE).display()));
        if let Some(path) = &self.output_log {
            ui.label(format!(
                "The download record, counting what each run downloaded and naming what failed, is {}.",
                path.display()
            ));
        }
    }

    pub(super) fn show_settings(&mut self, ui: &mut Ui) {
        heading(ui, "Settings", 2);
        self.appearance_section(ui);
        ui.add_space(8.0);
        self.naming_section(ui);
        ui.add_space(8.0);
        self.where_kept_section(ui);
        ui.add_space(8.0);
        self.updates_section(ui);
    }
}
