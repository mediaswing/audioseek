//! What the background threads send the window, and how. Downloading
//! ([`crate::download`]), listing a podcast's episodes, and checking for a new
//! version ([`crate::update`]) run on threads of their own, so the window keeps
//! answering the keyboard and the screen reader, and each reports back with a
//! [`Msg`].

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use crate::download::{Estimate, Summary};
use crate::feed::{self, Episode};
use crate::i18n::t;
use crate::library::Saved;
use crate::records::Records;
use crate::update::{self, Version};

pub enum Msg {
    /// What is happening now, for the status bar.
    Status(String),
    /// How far through the downloads, and the progress bar's text.
    Progress(f32, String),
    /// An episode was downloaded, as a sentence for the debug log.
    Downloaded(String),
    /// Something couldn't be downloaded, or a feed read, as a sentence for the
    /// debug log.
    Failed(String),
    /// Every feed has been read: what there is to download and how long it is
    /// likely to take. Downloading waits for [`crate::download::Control::answer`].
    Estimate(Estimate),
    /// The episodes asked for with this number, or why the podcast's feed
    /// couldn't be read, as a sentence.
    Episodes(u64, Result<Listing, String>),
    /// The downloads have finished, been stopped, or failed outright.
    Finished(Summary),
    /// A newer version, if there is one, and whether the user asked.
    Update(Result<Option<Version>, String>, bool),
}

/// A podcast's episodes, for choosing which to download.
pub struct Listing {
    /// In the feed's order.
    pub episodes: Vec<Episode>,
    /// Whether each is already downloaded.
    pub downloaded: Vec<bool>,
}

/// Sends messages to the window and wakes it up to read them.
#[derive(Clone)]
pub struct Reporter {
    tx: Sender<Msg>,
    ctx: egui::Context,
}

impl Reporter {
    pub fn new(tx: Sender<Msg>, ctx: egui::Context) -> Self {
        Self { tx, ctx }
    }

    pub fn send(&self, msg: Msg) {
        let _ = self.tx.send(msg);
        self.ctx.request_repaint();
    }
}

/// An error as a sentence for the status bar and screen readers.
pub fn sentence(error: &anyhow::Error) -> String {
    let text = format!("{error:#}");
    let mut chars = text.chars();
    let mut out: String = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => t!("something-went-wrong"),
    };
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// Reads a podcast's feed to list its episodes, and sees which are in `dir`,
/// its folder, already. `request` is sent back with them.
pub fn list_episodes(rep: &Reporter, request: u64, records: Records, podcast: Saved, dir: PathBuf) {
    let rep = rep.clone();
    std::thread::spawn(move || {
        let list = || {
            let episodes = feed::fetch(&podcast.feed_url)?.episodes;
            let downloaded = records.downloaded(&episodes, &dir)?;
            Ok(Listing { episodes, downloaded })
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(list))
            .unwrap_or_else(|_| Err(anyhow::anyhow!(t!("error-crashed"))));
        let result = result.map_err(|e| {
            log::warn!("Could not list the episodes of {}: {e:#}", podcast.title);
            sentence(&e)
        });
        rep.send(Msg::Episodes(request, result));
    });
}

/// Asks GitHub whether there is a newer version. `requested` says whether the
/// user pressed the button, rather than the app starting.
pub fn check_for_update(rep: &Reporter, requested: bool) {
    let rep = rep.clone();
    std::thread::spawn(move || {
        let result =
            std::panic::catch_unwind(update::latest).unwrap_or_else(|_| Err(anyhow::anyhow!(t!("error-crashed"))));
        let result = result.map(update::newer).map_err(|e| {
            // Being offline is common and no fault of the app's.
            log::info!("Checking for updates failed: {e:#}");
            sentence(&e)
        });
        rep.send(Msg::Update(result, requested));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_become_sentences() {
        assert_eq!(sentence(&anyhow::anyhow!("the feed could not be downloaded")), "The feed could not be downloaded.");
        assert_eq!(sentence(&anyhow::anyhow!("")), "Something went wrong.");
    }
}
