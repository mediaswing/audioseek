//! The Podcasts tab: a table of the podcasts in the database, each with links
//! to its options ([`super::podcast_options`]) and to remove it. Screen readers
//! get it as a table, with a header row, so they can say which column and row
//! they are in.

use egui::accesskit::Role;
use egui::{Align, Layout, Sense, Ui, UiBuilder};

use super::podcast_options::{Options, podcast_menu};
use super::widgets::{CONTROL_HEIGHT, heading};
use super::{App, Tab};
use crate::i18n::t;
use crate::library::Saved;
use crate::opml;

/// What the Podcasts tab keeps.
#[derive(Default)]
pub(super) struct PodcastsState {
    /// The podcast whose Remove link gets the focus next, after the one before
    /// it was removed.
    focus_remove: Option<i64>,
    /// The podcast whose Options link gets the focus next, after its options
    /// were closed.
    pub(super) focus_options: Option<i64>,
    /// The options shown in place of the table.
    pub(super) options: Option<Options>,
    /// How many times a feed has been read for the options.
    pub(super) requests: u64,
}

/// The width of the Options column, and of the Remove column.
const LINK_WIDTH: f32 = 100.0;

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
                self.set_error(t!("library-unreadable", error = format!("{e:#}")));
            }
        }
    }

    /// Asks, then removes a podcast from the database. Its episodes stay.
    pub(super) fn remove_podcast(&mut self, id: i64) {
        let Some(index) = self.podcasts.iter().position(|p| p.id == id) else { return };
        let podcast = self.podcasts[index].clone();
        let question =
            t!("podcast-remove-question", podcast = podcast.title.as_str(), folder = podcast.folder.as_str());
        if !self.ask().confirm(&t!("podcast-remove-title"), &question) {
            return self.set_info(t!("podcast-kept", podcast = podcast.title));
        }
        if let Err(e) = self.library.remove(id) {
            log::error!("Could not remove podcast {id}: {e:#}");
            return self.set_error(t!("podcast-not-removed", podcast = podcast.title, error = format!("{e:#}")));
        }
        log::info!("Removed {} ({})", podcast.title, podcast.feed_url);
        self.reload_podcasts();
        // The focus goes to the next podcast's link, or else the one before.
        let next = self.podcasts.get(index).or_else(|| index.checked_sub(1).and_then(|i| self.podcasts.get(i)));
        match next {
            Some(next) if self.tab == Tab::Podcasts => self.podcasts_tab.focus_remove = Some(next.id),
            _ => self.focus_wanted = Some(self.tab.key()),
        }
        self.set_success(t!("podcast-removed", podcast = podcast.title));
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
        if self.show_podcast_options(ui) {
            return;
        }
        heading(ui, &Tab::Podcasts.name(), 2);
        if self.podcasts.is_empty() {
            ui.label(t!("podcasts-none-general"));
            return;
        }
        ui.label(t!("podcasts-count", podcasts = self.podcasts.len()));
        let mut remove = None;
        let mut options = None;
        let mut menu = None;
        let rows = self.podcasts.len();
        let names: Vec<String> = self.podcasts.iter().map(|p| self.podcast_name(p)).collect();
        scope(ui, "table", Layout::top_down(Align::Min), |ui| {
            let table = ui.unique_id();
            ui.ctx().accesskit_node_builder(table, |node| {
                node.set_role(Role::Table);
                node.set_label(t!("podcasts-table"));
                node.set_row_count(rows + 1);
                node.set_column_count(3);
            });
            row(ui, "header", 0, |ui, name_width| {
                cell(ui, name_width, Role::ColumnHeader, 0, |ui| {
                    ui.strong(t!("podcasts-column-podcast"));
                });
                cell(ui, LINK_WIDTH, Role::ColumnHeader, 1, |ui| {
                    ui.strong(t!("podcasts-column-options"));
                });
                cell(ui, LINK_WIDTH, Role::ColumnHeader, 2, |ui| {
                    ui.strong(t!("podcasts-column-remove"));
                });
            });
            ui.separator();
            for (index, (podcast, name)) in self.podcasts.iter().zip(&names).enumerate() {
                row(ui, &format!("podcast {}", podcast.id), index + 1, |ui, name_width| {
                    cell(ui, name_width, Role::Cell, 0, |ui| {
                        let text = match podcast.since {
                            Some(date) => t!("podcast-since", podcast = name.as_str(), date = date.in_words()),
                            None => name.clone(),
                        };
                        // Not reached with Tab, as the links do all that the menu does.
                        let label = ui.add(egui::Label::new(text).wrap().sense(Sense::CLICK));
                        if let Some(action) = podcast_menu(&label) {
                            menu = Some((podcast.id, action));
                        }
                    });
                    cell(ui, LINK_WIDTH, Role::Cell, 1, |ui| {
                        let link = ui.link(t!("podcast-options"));
                        let name = t!("options-heading", podcast = name.as_str());
                        ui.ctx().accesskit_node_builder(link.id, |node| node.set_label(name.clone()));
                        if self.podcasts_tab.focus_options == Some(podcast.id) {
                            self.podcasts_tab.focus_options = None;
                            link.request_focus();
                            link.scroll_to_me(Some(Align::Center));
                        }
                        if link.on_hover_text(name).clicked() {
                            options = Some(podcast.id);
                        }
                    });
                    cell(ui, LINK_WIDTH, Role::Cell, 2, |ui| {
                        let link = ui.link(t!("podcast-remove"));
                        let name = t!("podcast-remove-name", podcast = name.as_str());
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
        if let Some(id) = options {
            self.open_podcast_options(id);
        }
        if let Some((id, action)) = menu {
            self.podcast_menu_chosen(id, action);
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
        let name_width = (ui.available_width() - 2.0 * (LINK_WIDTH + ui.spacing().item_spacing.x)).max(100.0);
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
