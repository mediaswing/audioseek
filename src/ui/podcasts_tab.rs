//! The Podcasts tab: a table of the podcasts in the database, each with a link
//! to remove it. Screen readers get it as a table, with a header row, so they
//! can say which column and row they are in.

use egui::accesskit::Role;
use egui::{Align, Layout, Ui, UiBuilder};

use super::widgets::{CONTROL_HEIGHT, heading};
use super::{App, Tab};
use crate::library::Saved;
use crate::opml;

/// What the Podcasts tab keeps.
#[derive(Default)]
pub(super) struct PodcastsState {
    /// The podcast whose Remove link gets the focus next, after the one before
    /// it was removed.
    focus_remove: Option<i64>,
}

/// The width of the Remove column.
const REMOVE_WIDTH: f32 = 110.0;

impl App {
    /// Reads the podcasts when the app starts. The first time, after a version
    /// before the database, the podcasts in the OPML file used last are added.
    /// Only the first time, so that podcasts removed since don't come back.
    pub(super) fn load_podcasts(&mut self) {
        self.reload_podcasts();
        if !self.library.is_new() || !self.podcasts.is_empty() {
            return;
        }
        let Some(path) = self.settings.opml_path.clone() else { return };
        match opml::read(&path).and_then(|podcasts| self.library.add(&podcasts)) {
            Ok(added) => log::info!("Added {} podcasts from {}", added.new, path.display()),
            Err(e) => log::info!("Could not add the podcasts in the OPML file used last time: {e:#}"),
        }
        self.reload_podcasts();
    }

    /// Reads the podcasts from the database again, after a change.
    pub(super) fn reload_podcasts(&mut self) {
        match self.library.podcasts() {
            Ok(podcasts) => self.podcasts = podcasts,
            Err(e) => {
                log::error!("Could not read the list of podcasts: {e:#}");
                self.set_error(format!("Your list of podcasts could not be read: {e:#}."));
            }
        }
    }

    /// Asks, then removes a podcast from the database. Its episodes stay.
    fn remove_podcast(&mut self, id: i64) {
        let Some(index) = self.podcasts.iter().position(|p| p.id == id) else { return };
        let podcast = self.podcasts[index].clone();
        let question = format!(
            "Remove {} from your podcasts? Episodes already downloaded stay in its folder, {}.",
            podcast.title, podcast.folder
        );
        if !self.ask().confirm("Remove podcast?", &question) {
            return self.set_info(format!("{} is still in your podcasts.", podcast.title));
        }
        if let Err(e) = self.library.remove(id) {
            log::error!("Could not remove podcast {id}: {e:#}");
            return self.set_error(format!("{} could not be removed: {e:#}.", podcast.title));
        }
        log::info!("Removed {} ({})", podcast.title, podcast.feed_url);
        self.reload_podcasts();
        // The focus goes to the next podcast's link, or else the one before.
        let next = self.podcasts.get(index).or_else(|| index.checked_sub(1).and_then(|i| self.podcasts.get(i)));
        match next {
            Some(next) => self.podcasts_tab.focus_remove = Some(next.id),
            None => self.focus_wanted = Some(Tab::Podcasts.name()),
        }
        self.set_success(format!("Removed {}. Episodes already downloaded are still in its folder.", podcast.title));
    }

    /// What a podcast is called on screen: its title, and its feed's address
    /// as well if another podcast has the same title, so that each checkbox
    /// and link has a name of its own.
    pub(super) fn podcast_name(&self, podcast: &Saved) -> String {
        if self.podcasts.iter().filter(|p| p.title == podcast.title).count() > 1 {
            format!("{} ({})", podcast.title, podcast.feed_url)
        } else {
            podcast.title.clone()
        }
    }

    pub(super) fn show_podcasts(&mut self, ui: &mut Ui) {
        heading(ui, "Podcasts", 2);
        if self.podcasts.is_empty() {
            ui.label("None yet. Choose an OPML file on the General tab to add the podcasts in it.");
            return;
        }
        ui.label(format!(
            "{} in the order they were added. Removing one leaves the episodes already downloaded where they are.",
            crate::download::plural(self.podcasts.len(), "podcast")
        ));
        let mut remove = None;
        let rows = self.podcasts.len();
        let names: Vec<String> = self.podcasts.iter().map(|p| self.podcast_name(p)).collect();
        scope(ui, "table", Layout::top_down(Align::Min), |ui| {
            let table = ui.unique_id();
            ui.ctx().accesskit_node_builder(table, |node| {
                node.set_role(Role::Table);
                node.set_label("Your podcasts");
                node.set_row_count(rows + 1);
                node.set_column_count(2);
            });
            row(ui, "header", 0, |ui, name_width| {
                cell(ui, name_width, Role::ColumnHeader, 0, |ui| {
                    ui.strong("Podcast");
                });
                cell(ui, REMOVE_WIDTH, Role::ColumnHeader, 1, |ui| {
                    ui.strong("Remove");
                });
            });
            ui.separator();
            for (index, (podcast, name)) in self.podcasts.iter().zip(&names).enumerate() {
                row(ui, &format!("podcast {}", podcast.id), index + 1, |ui, name_width| {
                    cell(ui, name_width, Role::Cell, 0, |ui| {
                        ui.add(egui::Label::new(name).wrap());
                    });
                    cell(ui, REMOVE_WIDTH, Role::Cell, 1, |ui| {
                        let link = ui.link("Remove");
                        let name = format!("Remove {name}");
                        ui.ctx().accesskit_node_builder(link.id, |node| node.set_label(name.clone()));
                        if self.podcasts_tab.focus_remove == Some(podcast.id) {
                            self.podcasts_tab.focus_remove = None;
                            link.request_focus();
                        }
                        if link.on_hover_text(name).clicked() {
                            remove = Some(podcast.id);
                        }
                    });
                });
            }
        });
        if let Some(id) = remove {
            self.remove_podcast(id);
        }
    }
}

/// A part of the window laid out by `layout`, whose identity, and so the
/// keyboard focus, depends only on `salt`, as in [`super::widgets::stable_scope`].
fn scope<R>(ui: &mut Ui, salt: &str, layout: Layout, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.scope_id().with(salt);
    ui.scope_builder(UiBuilder::new().scope_id(id).layout(layout), add).inner
}

/// A row of the table, numbered from 0 for the header. `add` is given how wide
/// the name column is.
///
/// The row starts one control high, as `ui.horizontal` does. Given all the
/// height left, as a scope otherwise is, its contents would be centred in it,
/// and the table would sit at the bottom of the window instead of the top.
fn row(ui: &mut Ui, salt: &str, index: usize, add: impl FnOnce(&mut Ui, f32)) {
    let id = ui.scope_id().with(salt);
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), CONTROL_HEIGHT));
    let builder = UiBuilder::new().scope_id(id).max_rect(rect).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(builder, |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(Role::Row);
            node.set_row_index(index);
        });
        ui.set_min_height(CONTROL_HEIGHT);
        let name_width = (ui.available_width() - REMOVE_WIDTH - ui.spacing().item_spacing.x).max(100.0);
        add(ui, name_width);
    });
}

/// A cell `width` wide, in column `column`.
fn cell(ui: &mut Ui, width: f32, role: Role, column: usize, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(width, CONTROL_HEIGHT), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(role);
            node.set_column_index(column);
        });
        add(ui);
    });
}
