//! Checking for a new version: when the app starts, unless that is turned off,
//! and whenever the button on the Settings tab is pressed. A new version is
//! announced in the status bar and linked to from the Settings tab. One found
//! when the app starts is also shown in a dialog, which offers to open the
//! download page. Nothing is downloaded or installed by the app itself.

use egui::Ui;

use super::App;
use super::widgets::{dropdown_with_button, heading};
use crate::i18n::t;
use crate::update::{self, Version};
use crate::worker;

/// Where checking for a new version has got to.
#[derive(Default)]
pub(super) struct UpdateState {
    /// A newer version that GitHub has, once a check has found one.
    newer_version: Option<Version>,
    checking_for_updates: bool,
    /// The download page should open in the web browser on this frame.
    pub(super) open_downloads: bool,
}

impl App {
    /// The check when the app starts, if it is turned on. Its answer is only
    /// announced if there is a new version.
    pub fn check_for_updates_at_startup(&mut self) {
        if self.settings.check_updates {
            self.updates.checking_for_updates = true;
            worker::check_for_update(&self.rep, false);
        }
    }

    pub(super) fn check_for_updates_now(&mut self) {
        if self.updates.checking_for_updates {
            return self.set_info(t!("updates-already-checking"));
        }
        self.updates.checking_for_updates = true;
        self.set_info(t!("updates-checking"));
        worker::check_for_update(&self.rep, true);
    }

    pub(super) fn update_checked(&mut self, result: Result<Option<Version>, String>, requested: bool) {
        self.updates.checking_for_updates = false;
        let current = Version::current();
        match result {
            Ok(Some(newer)) => {
                self.updates.newer_version = Some(newer);
                // Checking by hand happens on the Settings tab, beside the link.
                if !requested
                    && self.ask().confirm(
                        &t!("updates-title"),
                        &t!(
                            "updates-question",
                            newer = newer.to_string(),
                            app = crate::APP_TITLE,
                            current = current.to_string(),
                        ),
                    )
                {
                    self.updates.open_downloads = true;
                    return self.set_info(t!("updates-opening", newer = newer.to_string()));
                }
                // At startup, a problem already in the status bar matters more.
                if requested || !self.status.error {
                    self.set_info(t!(
                        "updates-available",
                        newer = newer.to_string(),
                        app = crate::APP_TITLE,
                        current = current.to_string(),
                    ));
                }
            }
            Ok(None) => {
                self.updates.newer_version = None;
                if requested {
                    self.set_success(t!("updates-latest", current = current.to_string()));
                }
            }
            // At startup, a failed check isn't worth interrupting anyone for.
            Err(e) if requested => self.set_error(t!("updates-failed", reason = e)),
            Err(_) => {}
        }
    }

    pub(super) fn updates_section(&mut self, ui: &mut Ui) {
        heading(ui, &t!("updates-heading"), 3);
        let current = Version::current();
        let about = match self.updates.newer_version {
            Some(newer) => t!("updates-version-newer", current = current.to_string(), newer = newer.to_string()),
            None => t!("updates-version", current = current.to_string()),
        };
        ui.label(about);
        if let Some(newer) = self.updates.newer_version {
            // Opens in the web browser. Hovering shows where it goes.
            let link = t!("updates-link", newer = newer.to_string());
            ui.vertical_centered(|ui| ui.hyperlink_to(link, update::RELEASES_URL));
        }
        let options = [t!("updates-yes"), t!("updates-no")];
        let mut index = usize::from(!self.settings.check_updates);
        let row = dropdown_with_button(
            ui,
            "check_updates",
            &t!("updates-label"),
            &options,
            &mut index,
            "check_now",
            &t!("updates-check"),
        );
        if row.changed {
            self.settings.check_updates = index == 0;
            if let Err(problem) = self.save_settings() {
                self.set_error(problem);
            }
        }
        if row.clicked {
            self.check_for_updates_now();
        }
    }
}
