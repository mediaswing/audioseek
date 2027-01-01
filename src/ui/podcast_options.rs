//! A podcast's options, which take the place of the table on the Podcasts tab:
//! the date its episodes are downloaded from, and a list of its episodes to
//! choose from and download. They open from the menu that right-clicking a
//! podcast's name brings up, or from the Options link in the table, which the
//! keyboard and screen readers can reach.

use std::collections::HashSet;

use egui::{Align, Response, Ui};

use super::widgets::{RowButton, button_row, full_button, full_checkbox, heading, path_field, stable_scope};
use super::{App, Tab};
use crate::download::{Choice, Order};
use crate::feed::{self, Episode};
use crate::i18n::t;
use crate::naming;
use crate::worker::{self, Listing};

/// How many episodes are listed at first, and how many more each time. Some
/// podcasts have thousands, which would be slow to draw and to Tab through.
const PAGE: usize = 100;

/// Names the controls given the focus when the options open.
const BACK: &str = "options_back";
const SINCE: &str = "options_since";

/// What was chosen from a podcast's menu.
#[derive(Clone, Copy)]
pub(super) enum MenuAction {
    Episodes,
    Since,
    Remove,
}

/// The options that are open.
pub(super) struct Options {
    /// The podcast, by its id in the database.
    podcast: i64,
    since_input: String,
    /// The number of the latest reading of the feed, until it has been read.
    /// The replies to any before it are out of date.
    request: Option<u64>,
    /// That reading is only to bring the list up to date, so how it goes isn't
    /// announced over what is in the status bar.
    quiet: bool,
    /// Why the feed couldn't be read, as a sentence.
    problem: Option<String>,
    /// Every episode in the feed, in its order.
    episodes: Vec<Episode>,
    /// The same, newest first, as listed.
    rows: Vec<Row>,
    /// How many of the rows are shown.
    shown: usize,
    /// The row to give the focus to, after more are shown.
    focus_row: Option<usize>,
    /// The row with the focus, if one has it.
    focused: Option<usize>,
    /// Drawn for the first time next, so the top has to be scrolled to.
    opened: bool,
}

struct Row {
    /// Its place in `Options::episodes`.
    episode: usize,
    name: String,
    /// Already downloaded, so it can't be ticked.
    there: bool,
    ticked: bool,
}

#[derive(Clone, Copy)]
enum Action {
    Download,
    TickAll,
    UntickAll,
}

/// The menu that right-clicking `name`, a podcast's name, brings up.
pub(super) fn podcast_menu(name: &Response) -> Option<MenuAction> {
    let mut chosen = None;
    name.context_menu(|ui| {
        for (text, action) in [
            (t!("menu-episodes"), MenuAction::Episodes),
            (t!("menu-since"), MenuAction::Since),
            (t!("podcast-remove"), MenuAction::Remove),
        ] {
            if ui.button(text).clicked() {
                chosen = Some(action);
            }
        }
    });
    chosen
}

/// The episodes newest first, with those that have no date last.
fn rows(listing: &Listing, ticked: &HashSet<String>) -> Vec<Row> {
    let mut order = naming::oldest_to_newest(&listing.episodes);
    order.reverse();
    order.sort_by_key(|&i| listing.episodes[i].date.is_none());
    let row = |index: usize| {
        let episode = &listing.episodes[index];
        let there = listing.downloaded[index];
        let title = if episode.title.is_empty() { t!("episode-untitled") } else { episode.title.clone() };
        let name = match episode.date {
            Some(date) => format!("{title} ({})", date.in_words()),
            None => title,
        };
        Row { episode: index, name, there, ticked: !there && ticked.contains(&episode.url) }
    };
    order.into_iter().map(row).collect()
}

impl App {
    pub(super) fn podcast_menu_chosen(&mut self, id: i64, action: MenuAction) {
        match action {
            MenuAction::Episodes => self.open_options(id, BACK),
            MenuAction::Since => self.open_options(id, SINCE),
            MenuAction::Remove => self.remove_podcast(id),
        }
    }

    /// Opens a podcast's options with the focus on the Back button.
    pub(super) fn open_podcast_options(&mut self, id: i64) {
        self.open_options(id, BACK);
    }

    fn open_options(&mut self, id: i64, focus: &'static str) {
        let Some(podcast) = self.podcasts.iter().find(|p| p.id == id) else { return };
        let title = podcast.title.clone();
        let since_input = podcast.since.map(|d| d.in_words()).unwrap_or_default();
        if self.tab != Tab::Podcasts {
            self.switch_tab(Tab::Podcasts);
        }
        self.podcasts_tab.options = Some(Options {
            podcast: id,
            since_input,
            request: None,
            quiet: false,
            problem: None,
            episodes: Vec::new(),
            rows: Vec::new(),
            shown: PAGE,
            focus_row: None,
            focused: None,
            opened: true,
        });
        self.focus_wanted = Some(focus);
        self.set_info(t!("reading-feed", podcast = title));
        self.list_episodes(false);
    }

    /// Reads the feed of the podcast whose options are open, if any are, to list
    /// its episodes. Any already listed stay until it has been read. `quiet` is
    /// for bringing the list up to date, when the user hasn't asked for it.
    pub(super) fn list_episodes(&mut self, quiet: bool) {
        let Some(options) = &mut self.podcasts_tab.options else { return };
        let Some(podcast) = self.podcasts.iter().find(|p| p.id == options.podcast) else { return };
        match self.library.records() {
            Ok(records) => {
                self.podcasts_tab.requests += 1;
                let request = self.podcasts_tab.requests;
                options.request = Some(request);
                options.quiet = quiet;
                options.problem = None;
                let dir = self.settings.download_dir.join(&podcast.folder);
                worker::list_episodes(&self.rep, request, records, podcast.clone(), dir);
            }
            Err(e) => {
                log::error!("Could not open the record of downloaded episodes: {e:#}");
                let problem = worker::sentence(&e);
                options.problem = Some(problem.clone());
                if !quiet {
                    self.set_error(problem);
                }
            }
        }
    }

    /// The feed has been read for `request`, or couldn't be.
    pub(super) fn episodes_listed(&mut self, request: u64, result: Result<Listing, String>) {
        // The options may have been closed since, or the feed read again.
        let Some(options) = self.podcasts_tab.options.as_mut().filter(|o| o.request == Some(request)) else { return };
        options.request = None;
        let first = options.rows.is_empty();
        let quiet = options.quiet;
        match result {
            Ok(listing) => {
                let ticked = options.ticked();
                let focused = options.focused.and_then(|i| options.rows.get(i));
                let focused = focused.map(|r| options.episodes[r.episode].url.clone());
                options.rows = rows(&listing, &ticked);
                options.episodes = listing.episodes;
                // The checkbox with the focus goes if its episode has been
                // downloaded, so the focus moves on to the next one.
                let place = focused.and_then(|url| {
                    options.rows.iter().position(|r| r.there && options.episodes[r.episode].url == url)
                });
                if let Some(place) = place {
                    options.focused = None;
                    let shown = options.shown.min(options.rows.len());
                    options.focus_row = (place..shown).find(|&i| !options.rows[i].there);
                    if options.focus_row.is_none() {
                        self.focus_wanted = Some(BACK);
                    }
                }
                if first && !quiet {
                    let (episodes, there) = (options.rows.len(), options.rows.iter().filter(|r| r.there).count());
                    self.set_info(t!("episodes-listed", episodes = episodes, downloaded = there));
                }
            }
            Err(problem) if first => {
                options.problem = Some(problem.clone());
                if !quiet {
                    self.set_error(t!("episodes-not-listed", reason = problem));
                }
            }
            Err(problem) => log::info!("The list of episodes wasn't brought up to date: {problem}"),
        }
    }

    /// Saves a date that was typed without pressing Enter, before Download All
    /// goes by it. Returns whether it could, if there was one.
    pub(super) fn save_typed_since(&mut self) -> bool {
        let Some(options) = &self.podcasts_tab.options else { return true };
        let Some(podcast) = self.podcasts.iter().find(|p| p.id == options.podcast) else { return true };
        let typed = options.since_input.trim();
        let since = feed::typed_date(typed);
        if since == podcast.since && (since.is_some() || typed.is_empty()) {
            return true;
        }
        self.save_since();
        if self.status.error {
            // So that the box the error is about can be seen.
            if self.tab != Tab::Podcasts {
                self.switch_tab(Tab::Podcasts);
            }
            self.focus_wanted = Some(SINCE);
            return false;
        }
        true
    }

    fn save_since(&mut self) {
        let Some(options) = &mut self.podcasts_tab.options else { return };
        let Some(podcast) = self.podcasts.iter_mut().find(|p| p.id == options.podcast) else { return };
        let typed = options.since_input.trim();
        let since = feed::typed_date(typed);
        if since.is_none() && !typed.is_empty() {
            return self.set_error(t!("since-not-a-date"));
        }
        if let Err(e) = self.library.set_since(podcast.id, since) {
            log::error!("Could not save the date of podcast {}: {e:#}", podcast.id);
            return self.set_error(t!("podcast-tick-unsaved", error = format!("{e:#}")));
        }
        podcast.since = since;
        options.since_input = since.map(|d| d.in_words()).unwrap_or_default();
        let title = podcast.title.clone();
        self.set_success(match since {
            Some(date) => t!("since-set", podcast = title, date = date.in_words()),
            None => t!("since-cleared", podcast = title),
        });
    }

    fn download_ticked(&mut self) {
        if self.general.job.is_some() {
            return self.set_error(t!("downloads-already-going"));
        }
        let Some(options) = &self.podcasts_tab.options else { return };
        let Some(podcast) = self.podcasts.iter().find(|p| p.id == options.podcast) else { return };
        let urls = options.ticked();
        if urls.is_empty() {
            return self.set_error(t!("episodes-none-ticked"));
        }
        let choice = Choice::Picked { episodes: options.episodes.clone(), urls };
        let order = Order { podcast: podcast.clone(), choice };
        self.start_downloads(vec![order], self.settings.download_dir.clone());
    }

    fn close_options(&mut self) {
        if let Some(options) = self.podcasts_tab.options.take() {
            self.podcasts_tab.focus_options = Some(options.podcast);
        }
    }

    /// Shows the options that are open. Returns whether there are any.
    pub(super) fn show_podcast_options(&mut self, ui: &mut Ui) -> bool {
        let id = self.podcasts_tab.options.as_ref().map(|o| o.podcast);
        let Some(podcast) = self.podcasts.iter().find(|p| Some(p.id) == id) else {
            // None are open, or the podcast has been removed.
            self.podcasts_tab.options = None;
            return false;
        };
        let name = self.podcast_name(podcast);
        let focus_back = self.wants_focus(BACK);
        let focus_since = self.wants_focus(SINCE);
        let Some(options) = &mut self.podcasts_tab.options else { return false };
        if std::mem::take(&mut options.opened) {
            ui.scroll_to_cursor(Some(Align::TOP));
        }
        heading(ui, &t!("options-heading", podcast = name), 2);
        let back = full_button(ui, BACK, &t!("options-back"), None);
        if focus_back {
            back.request_focus();
        }

        heading(ui, &t!("since-heading"), 3);
        let since = path_field(ui, &t!("since-label"), "since", &mut options.since_input, &t!("since-save"), None);
        if focus_since {
            since.field.request_focus();
        }

        heading(ui, &t!("episodes-heading"), 3);
        let mut retry = false;
        let mut pressed = None;
        if !options.rows.is_empty() {
            pressed = options.show_episodes(ui);
        } else if options.request.is_some() {
            ui.label(t!("episodes-loading"));
        } else if let Some(problem) = &options.problem {
            ui.label(t!("episodes-not-listed", reason = problem.as_str()));
            retry = full_button(ui, "episodes_retry", &t!("episodes-retry"), None).clicked();
        } else {
            ui.label(t!("episodes-none"));
        }

        if back.clicked() {
            self.close_options();
        } else if since.entered || since.choose {
            self.save_since();
        } else if retry {
            self.focus_wanted = Some(BACK);
            self.list_episodes(false);
        } else if let Some(Action::Download) = pressed {
            self.download_ticked();
        }
        true
    }
}

impl Options {
    /// The addresses of the episodes ticked.
    fn ticked(&self) -> HashSet<String> {
        self.rows.iter().filter(|r| r.ticked).map(|r| self.episodes[r.episode].url.clone()).collect()
    }

    /// The buttons and the list of episodes. Returns the button pressed, if any.
    fn show_episodes(&mut self, ui: &mut Ui) -> Option<Action> {
        ui.label(t!("episodes-intro"));
        let (download, tick, untick) = (t!("episodes-download"), t!("episodes-tick-all"), t!("episodes-untick-all"));
        let button = |action, salt, text| RowButton { action, salt, text, shortcut: None };
        let pressed = button_row(
            ui,
            &[
                button(Action::Download, "episodes_download", &download),
                button(Action::TickAll, "episodes_tick_all", &tick),
                button(Action::UntickAll, "episodes_untick_all", &untick),
            ],
        );
        match pressed {
            Some(Action::TickAll) => self.rows.iter_mut().for_each(|r| r.ticked = !r.there),
            Some(Action::UntickAll) => self.rows.iter_mut().for_each(|r| r.ticked = false),
            _ => {}
        }
        let ticked = self.rows.iter().filter(|r| r.ticked).count();
        ui.label(t!("episodes-ticked", ticked = ticked, episodes = self.rows.len()));
        let focus_row = self.focus_row.take();
        let mut focused = None;
        stable_scope(ui, "episodes", |ui| {
            for (index, row) in self.rows.iter_mut().enumerate().take(self.shown) {
                if row.there {
                    // Nothing to tick, but listed, so that it isn't missed.
                    ui.add(egui::Label::new(t!("episode-there", episode = row.name.as_str())).wrap());
                    continue;
                }
                let checkbox = full_checkbox(ui, &format!("episode {index}"), &mut row.ticked, &row.name);
                if focus_row.is_some_and(|wanted| wanted == index) {
                    checkbox.request_focus();
                }
                if checkbox.has_focus() {
                    focused = Some(index);
                }
            }
        });
        self.focused = focused;
        let more = self.rows.len().saturating_sub(self.shown).min(PAGE);
        if more > 0 && full_button(ui, "episodes_more", &t!("episodes-more", episodes = more), None).clicked() {
            // The focus goes to the first of them that can be ticked.
            self.focus_row = (self.shown..self.shown + more).find(|&i| !self.rows[i].there);
            self.shown += more;
        }
        pressed
    }
}
