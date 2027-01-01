//! The window: tabs down the left, the selected pane on the right, and a status
//! bar along the bottom, as in Common Speech Output.
//!
//! Accessibility comes first here:
//! * egui publishes the interface to screen readers through AccessKit (UI
//!   Automation on Windows, NSAccessibility on macOS, AT-SPI on Linux).
//! * Every field and dropdown is linked to its visible label, tabs have the tab
//!   role and selected state, and the status bar is a live region, so progress
//!   and errors are announced without moving the focus.
//! * Everything works from the keyboard: Tab and Shift+Tab move between
//!   controls, Space or Enter activates them, and the shortcuts in
//!   `shortcuts.rs` work from anywhere. Tests in `tests.rs` hold this in place.

mod appearance;
mod general;
mod playback_tab;
mod podcast_options;
mod podcasts_tab;
mod settings_tab;
mod shortcuts;
#[cfg(test)]
mod tests;
mod updates;
mod widgets;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use egui::accesskit::{Live, Role};
use egui::{RichText, Ui};

use crate::i18n::{self, t};
use crate::library::{Library, Saved};
use crate::player::Audio;
use crate::settings::{Settings, Store};
use crate::sounds::Sound;
use crate::worker::{Msg, Reporter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    General,
    Podcasts,
    Settings,
    Playback,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::General, Tab::Podcasts, Tab::Settings, Tab::Playback];

    /// Names its button for the focus, the same in every language.
    fn key(self) -> &'static str {
        match self {
            Tab::General => "general",
            Tab::Podcasts => "podcasts",
            Tab::Settings => "settings",
            Tab::Playback => "playback",
        }
    }

    fn name(self) -> String {
        match self {
            Tab::General => t!("tab-general"),
            Tab::Podcasts => t!("tab-podcasts"),
            Tab::Settings => t!("tab-settings"),
            Tab::Playback => t!("tab-playback"),
        }
    }

    /// With an icon, as on the window. Screen readers get `name` instead.
    fn label(self) -> String {
        let icon = match self {
            Tab::General => "🏠",
            Tab::Podcasts => "📻",
            Tab::Settings => "⚙",
            Tab::Playback => "🎧",
        };
        format!("{icon}  {}", self.name())
    }
}

/// The native dialogs, and the sounds that say how things went, behind a trait
/// so the tests can stand in for them.
pub trait Dialogs {
    fn pick_file(&self, title: &str, kinds: &str, extensions: &[&str]) -> Option<PathBuf>;
    fn pick_folder(&self, title: &str) -> Option<PathBuf>;
    fn confirm(&self, title: &str, question: &str) -> bool;
    /// Tells the user something, with an OK button. `problem` shows it as a warning.
    fn tell(&self, title: &str, text: &str, problem: bool);
    fn play(&self, sound: Sound);
}

/// Yes and No in the app's language, and what the dialog answers for Yes.
///
/// On Windows they are in the system's language instead: there, custom labels
/// need rfd's `common-controls-v6` feature and a manifest to go with it, and
/// without those would turn into OK and Cancel.
fn yes_or_no() -> (rfd::MessageButtons, rfd::MessageDialogResult) {
    if cfg!(windows) {
        (rfd::MessageButtons::YesNo, rfd::MessageDialogResult::Yes)
    } else {
        let yes = t!("dialog-yes");
        (rfd::MessageButtons::OkCancelCustom(yes.clone(), t!("dialog-no")), rfd::MessageDialogResult::Custom(yes))
    }
}

/// The operating system's own dialogs, which screen readers already know.
pub struct NativeDialogs;

impl Dialogs for NativeDialogs {
    fn pick_file(&self, title: &str, kinds: &str, extensions: &[&str]) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).add_filter(kinds, extensions).pick_file()
    }

    fn pick_folder(&self, title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).pick_folder()
    }

    fn confirm(&self, title: &str, question: &str) -> bool {
        let (buttons, yes) = yes_or_no();
        rfd::MessageDialog::new().set_title(title).set_description(question).set_buttons(buttons).show() == yes
    }

    fn tell(&self, title: &str, text: &str, problem: bool) {
        rfd::MessageDialog::new()
            .set_title(title)
            .set_description(text)
            .set_level(if problem { rfd::MessageLevel::Warning } else { rfd::MessageLevel::Info })
            .set_buttons(rfd::MessageButtons::OkCustom(t!("dialog-ok")))
            .show();
    }

    fn play(&self, sound: Sound) {
        crate::sounds::play(sound);
    }
}

struct Status {
    text: String,
    error: bool,
}

pub struct App {
    store: Store,
    settings: Settings,
    /// The podcasts the app knows about, and the copy of them on screen.
    library: Library,
    podcasts: Vec<Saved>,
    rep: Reporter,
    rx: Receiver<Msg>,
    dialogs: Box<dyn Dialogs>,
    /// Plays episodes, for the Playback tab.
    audio: Box<dyn Audio>,
    tab: Tab,
    status: Status,
    /// A control waiting to be given the keyboard focus, by name.
    focus_wanted: Option<&'static str>,
    /// Escape was pressed, and hasn't been acted on yet.
    escape_pressed: bool,
    /// F1 has replaced the selected tab's controls with the keyboard shortcuts.
    shortcuts_open: bool,
    focus_before_shortcuts: Option<egui::Id>,
    general: general::GeneralState,
    podcasts_tab: podcasts_tab::PodcastsState,
    playback: playback_tab::PlaybackState,
    /// Checking for a new version, at startup or from the Settings tab.
    updates: updates::UpdateState,
    /// Where each run's counts and failures are added, if anywhere.
    output_log: Option<PathBuf>,
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        store: Store,
        library: Library,
        dialogs: Box<dyn Dialogs>,
        audio: Box<dyn Audio>,
        problem: String,
    ) -> Self {
        let (tx, rx) = channel();
        let rep = Reporter::new(tx, ctx.clone());
        let mut problems = vec![problem];
        let settings = store.load().unwrap_or_else(|e| {
            log::warn!("Could not read the settings: {e:#}");
            problems.push(t!("settings-unreadable", error = format!("{e:#}")));
            if let Some(copy) = store.keep_damaged() {
                problems.push(t!("settings-copied", path = copy.display().to_string()));
            }
            Settings::default()
        });
        i18n::set_language(settings.language);
        appearance::apply(ctx, settings.appearance);
        ctx.all_styles_mut(|style| {
            style.spacing.interact_size.y = widgets::CONTROL_HEIGHT;
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
            style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(16.0));
            style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
        });
        let problem = problems.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
        let mut app = Self {
            general: general::GeneralState::new(&settings),
            podcasts_tab: podcasts_tab::PodcastsState::default(),
            playback: playback_tab::PlaybackState::default(),
            library,
            podcasts: Vec::new(),
            updates: updates::UpdateState::default(),
            output_log: None,
            settings,
            store,
            rep,
            rx,
            dialogs,
            audio,
            tab: Tab::General,
            status: Status { text: t!("ready"), error: false },
            focus_wanted: Some(Tab::General.key()),
            escape_pressed: false,
            shortcuts_open: false,
            focus_before_shortcuts: None,
        };
        if !problem.is_empty() {
            app.set_error(problem);
        }
        app.load_podcasts();
        app
    }

    /// Puts a message in the status bar, which screen readers announce. They
    /// ignore a live region whose text hasn't changed, so a repeated message
    /// gets a no-break space added to make it differ.
    fn announce(&mut self, text: String, error: bool) {
        log::info!("Status: {text}");
        let mut text = text;
        if text == self.status.text.trim_end_matches('\u{a0}') && !self.status.text.ends_with('\u{a0}') {
            text.push('\u{a0}');
        }
        self.status = Status { text, error };
    }

    fn set_info(&mut self, text: impl Into<String>) {
        self.announce(text.into(), false);
    }

    /// Like `set_info`, for something asked for that has been done, with the
    /// success sound.
    fn set_success(&mut self, text: impl Into<String>) {
        self.announce(text.into(), false);
        self.sound(Sound::Success);
    }

    /// Reports something that couldn't be done, with the failure sound.
    fn set_error(&mut self, text: impl Into<String>) {
        self.announce(text.into(), true);
        self.sound(Sound::Failure);
    }

    /// Has each run of Download All add its counts and failures to `path`.
    pub fn set_output_log(&mut self, path: PathBuf) {
        self.output_log = Some(path);
    }

    /// Plays a sound, unless sounds are turned off on the Settings tab.
    fn sound(&self, sound: Sound) {
        if self.settings.play_sounds {
            self.dialogs.play(sound);
        }
    }

    /// The dialogs, for asking something now: plays the alert sound first.
    fn ask(&self) -> &dyn Dialogs {
        self.sound(Sound::Alert);
        &*self.dialogs
    }

    /// Saves the settings. A failure is a sentence for the caller to put in the
    /// status bar with its own news, so that neither hides the other.
    fn save_settings(&mut self) -> Result<(), String> {
        self.store.save(&self.settings).map_err(|e| {
            log::error!("Could not save the settings: {e:#}");
            t!("settings-unsaved", error = format!("{e:#}"))
        })
    }

    /// Saves the settings, then reports `done`. If they couldn't be saved,
    /// that is added to it, as an error.
    fn save_settings_then(&mut self, done: String) {
        match self.save_settings() {
            Ok(()) => self.set_info(done),
            Err(problem) => self.set_error(format!("{done} {problem}")),
        }
    }

    fn handle_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Status(text) => self.set_info(text),
                Msg::Progress(fraction, text) => self.general.progress = (fraction.clamp(0.0, 1.0), text),
                // No sound for each episode: the box at the end says how it went.
                Msg::Downloaded(text) => log::info!("{text}"),
                Msg::Failed(text) => log::warn!("{text}"),
                Msg::Estimate(estimate) => self.confirm_download(&estimate),
                Msg::Episodes(request, result) => self.episodes_listed(request, result),
                Msg::Finished(summary) => self.downloads_finished(&summary),
                Msg::Update(result, requested) => self.update_checked(result, requested),
            }
        }
    }

    /// Whether `name` is waiting for the focus. Asking takes the request away.
    fn wants_focus(&mut self, name: &str) -> bool {
        if self.focus_wanted == Some(name) {
            self.focus_wanted = None;
            true
        } else {
            false
        }
    }

    pub(crate) fn switch_tab(&mut self, tab: Tab) {
        if self.tab != tab {
            log::info!("Switched to tab {tab:?}");
            self.tab = tab;
        }
        if tab == Tab::Playback {
            self.refresh_episodes();
        }
        self.shortcuts_open = false;
        self.focus_before_shortcuts = None;
        self.focus_wanted = Some(tab.key());
    }

    fn tab_bar(&mut self, ui: &mut Ui) {
        // So screen readers can say "tab 1 of 4".
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(Role::TabList);
            node.set_label(t!("tabs"));
        });
        ui.add_space(8.0);
        for tab in Tab::ALL {
            let selected = self.tab == tab;
            let button = egui::Button::selectable(selected, RichText::new(tab.label()).size(15.0))
                .min_size(egui::vec2(ui.available_width(), 34.0));
            let resp = widgets::stable_scope(ui, tab.key(), |ui| ui.add(button));
            let shortcut = ui.ctx().format_shortcut(&shortcuts::tab(tab));
            ui.ctx().accesskit_node_builder(resp.id, |node| {
                node.set_role(Role::Tab);
                node.set_label(tab.name());
                node.set_selected(selected);
                node.set_keyboard_shortcut(shortcut.clone());
            });
            if self.wants_focus(tab.key()) {
                resp.request_focus();
            }
            if resp.on_hover_text(shortcut).clicked() {
                self.switch_tab(tab);
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.add_space(2.0);
        let colour = if self.status.error { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
        let resp = ui.add(egui::Label::new(RichText::new(&self.status.text).color(colour)).wrap());
        // An error interrupts whatever the screen reader is saying.
        let live = if self.status.error { Live::Assertive } else { Live::Polite };
        ui.ctx().accesskit_node_builder(resp.id, |node| {
            node.set_live(live);
        });
        ui.add_space(2.0);
    }

    /// An OPML file dropped on the window is opened.
    fn open_dropped_file(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            if self.tab != Tab::General {
                self.switch_tab(Tab::General);
            }
            self.close_shortcuts(ctx);
            self.open_opml(path);
        }
    }

    /// Everything inside the window, once a frame.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        // So that screen readers pronounce the window's words properly.
        ctx.accesskit_node_builder(egui::accesskit_root_id(), |node| node.set_language(i18n::current().code()));
        self.handle_messages();
        self.watch_playback(&ctx);
        if std::mem::take(&mut self.updates.open_downloads) {
            ctx.open_url(egui::OpenUrl::new_tab(crate::update::RELEASES_URL));
        }
        self.handle_shortcuts(&ctx);
        self.open_dropped_file(&ctx);
        egui::Panel::bottom("status_bar").show(ui, |ui| self.status_bar(ui));
        // The tabs give up some room when space is short, as when text is made
        // much larger, so the controls beside them stay usable.
        let tabs_width = (ui.available_width() * 0.34).clamp(110.0, 190.0);
        egui::Panel::left("tabs").resizable(false).exact_size(tabs_width).show(ui, |ui| self.tab_bar(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                // Keep clear of the scroll bar, so it doesn't cover the controls.
                ui.set_max_width(ui.available_width() - 14.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                match self.tab {
                    _ if self.shortcuts_open => self.shortcuts_view(ui),
                    Tab::General => self.show_general(ui),
                    Tab::Podcasts => self.show_podcasts(ui),
                    Tab::Settings => self.show_settings(ui),
                    Tab::Playback => self.show_playback(ui),
                }
            });
        });
        widgets::draw_focus_ring(&ctx);
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.take_escape(raw_input);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Gives the downloads time to stop and remove their unfinished .part
        // files, which they do at once unless a disk is very slow.
        if let Some(control) = &self.general.job {
            control.request_stop();
            if !control.wait_until_finished(std::time::Duration::from_secs(5)) {
                log::warn!("The downloads didn't stop in time, so unfinished .part files may be left");
            }
        }
        log::info!("Exiting");
    }
}
