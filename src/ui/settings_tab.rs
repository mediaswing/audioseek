//! The Settings tab. Everything here is saved as soon as it is changed.

use egui::Ui;

use super::widgets::{dropdown, full_checkbox, heading};
use super::{App, Tab, appearance};
use crate::i18n::{self, Language, t, yes_no};
use crate::naming::Scheme;
use crate::settings::{self, Appearance};

impl App {
    fn language_section(&mut self, ui: &mut Ui) {
        heading(ui, &t!("language-heading"), 3);
        // The computer's language first, then each of the app's.
        let choices: Vec<Option<Language>> = std::iter::once(None).chain(Language::ALL.map(Some)).collect();
        let names: Vec<String> = choices
            .iter()
            .map(|choice| match choice {
                Some(language) => language.name().to_owned(),
                None => t!("language-computer", language = Language::of_computer().name()),
            })
            .collect();
        let mut index = choices.iter().position(|c| *c == self.settings.language).unwrap_or(0);
        if dropdown(ui, "language", &t!("language-label"), &names, &mut index) {
            self.settings.language = choices[index];
            i18n::set_language(self.settings.language);
            self.save_settings_then(t!("language-changed"));
        }
    }

    fn appearance_section(&mut self, ui: &mut Ui) {
        heading(ui, &t!("appearance-heading"), 3);
        let names = Appearance::ALL.map(Appearance::description);
        let mut index = Appearance::ALL.iter().position(|a| *a == self.settings.appearance).unwrap_or(0);
        if dropdown(ui, "appearance", &t!("appearance-label"), &names, &mut index) {
            self.settings.appearance = Appearance::ALL[index];
            appearance::apply(ui.ctx(), self.settings.appearance);
            self.save_settings_then(self.settings.appearance.chosen());
        }
        let mut play = self.settings.play_sounds;
        if full_checkbox(ui, "play_sounds", &mut play, &t!("sounds-label")).changed() {
            self.settings.play_sounds = play;
            self.save_settings_then(if play { t!("sounds-on") } else { t!("sounds-off") });
        }
    }

    fn naming_section(&mut self, ui: &mut Ui) {
        heading(ui, &t!("naming-heading"), 3);
        let names = Scheme::ALL.map(Scheme::description);
        let mut index = Scheme::ALL.iter().position(|s| *s == self.settings.naming).unwrap_or(0);
        if dropdown(ui, "naming", &t!("naming-label"), &names, &mut index) {
            self.settings.naming = Scheme::ALL[index];
            // Downloads already going keep the names they started with.
            self.save_settings_then(t!(
                "naming-changed",
                scheme = self.settings.naming.key(),
                downloading = yes_no(self.general.job.is_some()),
            ));
        }
        ui.label(t!("naming-note"));
    }

    fn where_kept_section(&mut self, ui: &mut Ui) {
        heading(ui, &t!("kept-heading"), 3);
        let settings = match self.store.path() {
            Some(path) => t!("kept-settings", path = path.display().to_string()),
            None => t!("kept-settings-nowhere"),
        };
        ui.label(settings);
        let podcasts = match self.library.path() {
            Some(path) => t!("kept-podcasts", path = path.display().to_string()),
            None => t!("kept-podcasts-nowhere"),
        };
        ui.label(podcasts);
        ui.label(t!("kept-log", path = settings::data_dir().join(crate::logging::LOG_FILE).display().to_string()));
        if let Some(path) = &self.output_log {
            ui.label(t!("kept-record", path = path.display().to_string()));
        }
    }

    pub(super) fn show_settings(&mut self, ui: &mut Ui) {
        heading(ui, &Tab::Settings.name(), 2);
        self.language_section(ui);
        ui.add_space(8.0);
        self.appearance_section(ui);
        ui.add_space(8.0);
        self.naming_section(ui);
        ui.add_space(8.0);
        self.where_kept_section(ui);
        ui.add_space(8.0);
        self.updates_section(ui);
    }
}
