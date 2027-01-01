//! Drives the whole window the way a keyboard and screen reader user would:
//! pressing keys, then looking at the accessibility tree AccessKit gives to
//! screen readers. Only the right-click menu is opened with the pointer, as all
//! it does can be done from the keyboard elsewhere.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::accesskit::{Live, Role};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;

/// Stands in for the native dialogs: answers from a list, and remembers asks.
#[derive(Clone, Default)]
struct Script {
    files: Rc<RefCell<VecDeque<PathBuf>>>,
    asked: Rc<RefCell<Vec<String>>>,
    /// Answers to `confirm`, in turn; No once they run out.
    answers: Rc<RefCell<VecDeque<bool>>>,
    /// The questions `confirm` was asked, and what `tell` said.
    questions: Rc<RefCell<Vec<String>>>,
    sounds: Rc<RefCell<Vec<Sound>>>,
    audio: Rc<RefCell<FakeAudio>>,
}

/// Stands in for the output device: the tests say how far it has played.
#[derive(Default)]
struct FakeAudio {
    /// The file open, if any.
    path: Option<PathBuf>,
    position: Duration,
    paused: bool,
    finished: bool,
    lost: bool,
}

/// How long every episode is, as far as [`FakeAudio`] says.
const EPISODE_LENGTH: Duration = Duration::from_secs(3700);

impl Audio for Script {
    fn open(&mut self, path: &Path, from: Duration, paused: bool) -> anyhow::Result<Option<Duration>> {
        anyhow::ensure!(path.exists(), "the file could not be opened");
        anyhow::ensure!(from < EPISODE_LENGTH, crate::player::PastEnd);
        *self.audio.borrow_mut() =
            FakeAudio { path: Some(path.to_owned()), position: from, paused, ..Default::default() };
        Ok(Some(EPISODE_LENGTH))
    }
    fn set_paused(&mut self, paused: bool) {
        self.audio.borrow_mut().paused = paused;
    }
    fn close(&mut self) {
        *self.audio.borrow_mut() = FakeAudio::default();
    }
    fn position(&self) -> Duration {
        self.audio.borrow().position
    }
    fn finished(&self) -> bool {
        self.audio.borrow().finished
    }
    fn lost(&self) -> bool {
        self.audio.borrow().lost
    }
}

impl Dialogs for Script {
    fn pick_file(&self, title: &str, _: &str, _: &[&str]) -> Option<PathBuf> {
        self.asked.borrow_mut().push(title.to_owned());
        self.files.borrow_mut().pop_front()
    }
    fn pick_folder(&self, title: &str) -> Option<PathBuf> {
        self.asked.borrow_mut().push(title.to_owned());
        self.files.borrow_mut().pop_front()
    }
    fn confirm(&self, title: &str, question: &str) -> bool {
        self.asked.borrow_mut().push(title.to_owned());
        self.questions.borrow_mut().push(question.to_owned());
        self.answers.borrow_mut().pop_front().unwrap_or(false)
    }
    fn tell(&self, title: &str, text: &str, _: bool) {
        self.asked.borrow_mut().push(title.to_owned());
        self.questions.borrow_mut().push(text.to_owned());
    }
    fn play(&self, sound: Sound) {
        self.sounds.borrow_mut().push(sound);
    }
}

/// The app is made during the first frame, so that it can use the harness's context.
type Window = Harness<'static, Option<App>>;

fn window() -> (Window, Script) {
    window_with(Store::in_memory(), Library::in_memory().unwrap())
}

/// A window whose settings and list of podcasts are kept where the test says.
fn window_with(store: Store, library: Library) -> (Window, Script) {
    let script = Script::default();
    let mut parts = Some((store, library));
    let dialogs = script.clone();
    let mut harness = Harness::builder().with_size(egui::vec2(1000.0, 1200.0)).build_ui_state(
        move |ui, app: &mut Option<App>| {
            let app = app.get_or_insert_with(|| {
                let dialogs = dialogs.clone();
                let (store, library) = parts.take().expect("made once");
                App::new(ui.ctx(), store, library, Box::new(dialogs.clone()), Box::new(dialogs), String::new())
            });
            app.show(ui);
        },
        None,
    );
    harness.run_steps(3);
    (harness, script)
}

fn app(h: &Window) -> &App {
    h.state().as_ref().unwrap()
}

fn shortcut(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(3);
}

fn status(h: &Window) -> String {
    app(h).status.text.trim_end_matches('\u{a0}').to_owned()
}

fn focused_label(h: &Window) -> String {
    let node = h.root().query_all(egui_kittest::kittest::by()).find(|n| n.accesskit_node().is_focused());
    node.map(|n| n.accesskit_node().label().unwrap_or_default()).unwrap_or_default()
}

#[test]
fn starts_on_the_general_tab_with_its_tab_focused() {
    let (h, _) = window();
    assert_eq!(focused_label(&h), "General");
    let tab = h.get_by(|n| n.role() == Role::Tab && n.label().as_deref() == Some("General"));
    assert!(tab.accesskit_node().is_selected().unwrap_or(false));
    assert_eq!(h.get_by(|n| n.role() == Role::TabList).accesskit_node().label().as_deref(), Some("Tabs"));
}

#[test]
fn the_status_bar_is_a_live_region() {
    let (h, _) = window();
    h.get_by(|n| n.role() == Role::Label && n.live() == Live::Polite && n.value().as_deref() == Some("Ready."));
}

#[test]
fn tab_moves_through_every_control_in_order() {
    let (mut h, _) = window();
    let mut seen = Vec::new();
    for _ in 0..10 {
        h.key_press(Key::Tab);
        h.run_steps(2);
        seen.push(focused_label(&h));
    }
    let expected = [
        "Podcasts",
        "Settings",
        "Playback",
        "OPML file of podcast feeds. Type its path and press Enter, or use the button to choose it.",
        "Choose an OPML file",
        "Folder to download episodes into. Each podcast gets a folder of its own inside it. Type its path and press \
         Enter, or use the button to choose it.",
        "Choose a folder",
        "Download All",
        "Pause",
        "Stop",
    ];
    assert_eq!(seen[..expected.len()], expected);
}

#[test]
fn ctrl_3_goes_to_settings_and_f1_shows_the_shortcuts() {
    let (mut h, _) = window();
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    assert_eq!(app(&h).tab, Tab::Podcasts);
    assert_eq!(focused_label(&h), "Podcasts");
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    assert_eq!(app(&h).tab, Tab::Settings);
    assert_eq!(focused_label(&h), "Settings");
    shortcut(&mut h, Modifiers::NONE, Key::F1);
    assert!(app(&h).shortcuts_open);
    assert_eq!(focused_label(&h), "Keyboard shortcuts, one on each line");
    shortcut(&mut h, Modifiers::NONE, Key::F1);
    assert!(!app(&h).shortcuts_open);
    assert_eq!(focused_label(&h), "Settings", "the focus goes back");
}

#[test]
fn downloading_without_an_opml_file_says_what_to_do() {
    let (mut h, script) = window();
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    assert_eq!(status(&h), "Choose an OPML file of podcast feeds first.");
    assert!(app(&h).status.error);
    assert_eq!(script.sounds.borrow().last(), Some(&Sound::Failure));
    // An error interrupts whatever the screen reader is saying.
    h.get_by(|n| {
        n.role() == Role::Label
            && n.live() == Live::Assertive
            && n.value().as_deref() == Some("Choose an OPML file of podcast feeds first.")
    });
}

#[test]
fn pausing_with_nothing_running_says_so() {
    let (mut h, _) = window();
    shortcut(&mut h, Modifiers::COMMAND, Key::P);
    assert_eq!(status(&h), "Nothing is being downloaded.");
}

/// Presses Escape as eframe's `raw_input_hook` hands it over, which the
/// harness doesn't call.
fn escape(h: &mut Window) {
    h.state_mut().as_mut().unwrap().escape_pressed = true;
    h.run_steps(3);
}

#[test]
fn escape_asks_before_stopping_the_downloads() {
    let (mut h, script) = window();
    escape(&mut h);
    assert!(script.asked.borrow().is_empty(), "nothing to stop, so nothing to ask");

    let control = Arc::new(crate::download::Control::default());
    h.state_mut().as_mut().unwrap().general.job = Some(control);
    escape(&mut h);
    assert_eq!(*script.asked.borrow(), ["Stop downloading?"]);
    assert_eq!(status(&h), "Still downloading.");

    script.answers.borrow_mut().push_back(true);
    escape(&mut h);
    assert_eq!(script.asked.borrow().len(), 2);
    assert_eq!(status(&h), "Stopping.");
}

#[test]
fn a_file_that_isnt_opml_is_reported() {
    let (mut h, script) = window();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.xml");
    std::fs::write(&path, "<notes/>").unwrap();
    script.files.borrow_mut().push_back(path);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    assert_eq!(script.asked.borrow().as_slice(), ["Choose an OPML file of podcast feeds"]);
    assert_eq!(status(&h), "This isn't an OPML file.");
    assert_eq!(script.sounds.borrow().as_slice(), [Sound::Alert, Sound::Failure]);
}

/// A page the test server sends: its path, type and contents.
type Page = (&'static str, &'static str, Vec<u8>);

/// Serves pages over HTTP on this computer for as long as the test runs.
/// `pages` makes them, given the server's address. Returns the address.
fn serve(pages: impl FnOnce(&str) -> Vec<Page>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let pages = pages(&address);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            if reader.read_line(&mut request).is_err() {
                continue;
            }
            // Read to the end of the headers.
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            let reply = match pages.iter().find(|(p, _, _)| *p == path) {
                Some((_, kind, body)) => {
                    let mut reply = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .into_bytes();
                    reply.extend_from_slice(body);
                    reply
                }
                None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            };
            let mut stream = stream;
            let _ = stream.write_all(&reply);
        }
    });
    address
}

fn wait_until_finished(h: &mut Window) {
    let end = Instant::now() + Duration::from_secs(30);
    while app(h).general.job.is_some() {
        assert!(Instant::now() < end, "the downloads never finished");
        h.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    h.run_steps(2);
}

fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn downloads_every_episode_named_by_date_and_time_then_skips_them_next_time() {
    let feed = r#"<rss version="2.0"><channel><title>Test Show</title>
<item><title>Two</title><pubDate>Wed, 06 Mar 2024 09:00:00 GMT</pubDate>
  <enclosure url="ADDRESS/two.mp3" type="audio/mpeg"/></item>
<item><title>One (later the same day)</title><pubDate>Tue, 05 Mar 2024 18:00:00 GMT</pubDate>
  <enclosure url="ADDRESS/one-b" type="audio/x-m4a"/></item>
<item><title>One</title><pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate>
  <enclosure url="/one.mp3" type="audio/mpeg"/></item>
<item><title>Gone</title><pubDate>Mon, 04 Mar 2024 08:00:00 GMT</pubDate>
  <enclosure url="ADDRESS/missing.mp3" type="audio/mpeg"/></item>
</channel></rss>"#;
    let address = serve(|address| {
        vec![
            ("/feed.xml", "application/rss+xml", feed.replace("ADDRESS", address).into_bytes()),
            ("/two.mp3", "audio/mpeg", b"episode two".to_vec()),
            ("/one-b", "audio/x-m4a", b"episode one b".to_vec()),
            ("/one.mp3", "audio/mpeg", b"episode one".to_vec()),
        ]
    });

    let dir = tempfile::tempdir().unwrap();
    let opml = dir.path().join("feeds.opml");
    std::fs::write(
        &opml,
        format!(r#"<opml version="2.0"><body><outline text="Test: Show" xmlUrl="{address}/feed.xml"/></body></opml>"#),
    )
    .unwrap();
    let out = dir.path().join("out");

    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    assert_eq!(
        status(&h),
        "feeds.opml lists 1 podcast, now added to your podcasts. Press Download All to download the ticked ones."
    );
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    let record = dir.path().join("data").join("output.log");
    h.state_mut().as_mut().unwrap().set_output_log(record.clone());

    script.sounds.borrow_mut().clear();
    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    let asked = script.asked.borrow().clone();
    assert_eq!(asked[asked.len() - 2..], ["Download podcasts?", "Downloads finished, with problems"]);
    // The test server's files are too small to measure the speed with.
    let questions = script.questions.borrow().clone();
    assert_eq!(
        questions.get(questions.len() - 2).map(String::as_str),
        Some(
            "There are 4 episodes to download, roughly 200 MB in all. The speed of your connection couldn't be \
             measured, so how long it will take isn't known. Do you want to start downloading?"
        )
    );
    let show = out.join("Test Show");
    assert_eq!(files_in(&show), ["05-03-24-08-00.mp3", "05-03-24-18-00.m4a", "06-03-24-09-00.mp3"]);
    assert_eq!(std::fs::read(show.join("05-03-24-08-00.mp3")).unwrap(), b"episode one");
    assert_eq!(std::fs::read(show.join("05-03-24-18-00.m4a")).unwrap(), b"episode one b");
    assert_eq!(
        status(&h),
        "Finished. Downloaded 3 episodes, 0 already downloaded, 1 could not be downloaded. The download record, \
         named on the Settings tab, says which."
    );
    // The box at the end says the same, and in place of a sound for each
    // episode there is only the alert sound of each box.
    assert_eq!(script.questions.borrow().last(), Some(&status(&h)));
    assert_eq!(*script.sounds.borrow(), [Sound::Alert, Sound::Alert]);

    // Again: only the one that failed is tried.
    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(
        status(&h),
        "Finished. Downloaded 0 episodes, 3 already downloaded, 1 could not be downloaded. The download record, \
         named on the Settings tab, says which."
    );
    assert_eq!(files_in(&show).len(), 3, "no .part files are left behind");

    // Each run added its counts and named the episode that failed.
    let record = std::fs::read_to_string(&record).unwrap();
    let lines: Vec<&str> = record.lines().collect();
    assert_eq!(lines.len(), 4, "{record}");
    assert!(
        lines[0].ends_with(" UTC Finished: 3 downloaded, 1 failed, 0 already downloaded, 0 feeds could not be read"),
        "{record}"
    );
    assert!(lines[1].starts_with("    Test: Show: 04-03-24-08-00.mp3 (Gone) could not be downloaded."), "{record}");
    assert!(
        lines[2].ends_with(" UTC Finished: 0 downloaded, 1 failed, 3 already downloaded, 0 feeds could not be read"),
        "{record}"
    );
    assert!(lines[3].starts_with("    Test: Show: 04-03-24-08-00.mp3"), "{record}");
}

#[test]
fn a_download_record_that_cant_be_written_is_an_error() {
    let (mut h, script) = window();
    let dir = tempfile::tempdir().unwrap();
    // A file where the record's folder should be.
    let blocker = dir.path().join("data");
    std::fs::write(&blocker, b"").unwrap();
    let app = h.state_mut().as_mut().unwrap();
    app.set_output_log(blocker.join("output.log"));

    script.sounds.borrow_mut().clear();
    app.downloads_finished(&crate::download::Summary { downloaded: 2, ..Default::default() });
    assert!(app.status.error, "{}", app.status.text);
    let unwritten = "Finished. Downloaded 2 episodes, 0 already downloaded. The download record could not be written: ";
    assert!(app.status.text.starts_with(unwritten), "{}", app.status.text);
    assert_eq!(*script.sounds.borrow(), [Sound::Alert]);
    assert_eq!(script.asked.borrow().last().map(String::as_str), Some("Downloads finished, with problems"));

    app.downloads_finished(&crate::download::Summary { failed: 1, ..Default::default() });
    assert!(app.status.error);
    assert!(app.status.text.ends_with(" The debug log, named on the Settings tab, says which."), "{}", app.status.text);
}

#[test]
fn the_settings_tab_offers_to_check_for_updates() {
    let (mut h, _) = window();
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    let current = crate::update::Version::current();
    h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some(&format!("This is version {current}.")));
    let button = h.get_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Check for updates now"));
    let dropdown = h.get_by(|n| {
        n.role() == Role::ComboBox && n.label().as_deref() == Some("Check for updates when the app starts")
    });
    let (button, dropdown) =
        (button.accesskit_node().bounding_box().unwrap(), dropdown.accesskit_node().bounding_box().unwrap());
    assert_eq!(button.y0, dropdown.y0, "the button is beside the dropdown");
    assert!(button.x0 > dropdown.x1);
}

#[test]
fn the_naming_scheme_is_chosen_on_the_settings_tab_and_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut h, _) = window_with(Store::open(&path), Library::in_memory().unwrap());
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    tab_to(&mut h, "Name episodes by");
    h.key_press(Key::ArrowDown);
    h.run_steps(3);
    assert_eq!(status(&h), "Episodes will be named by date and title.");
    assert_eq!(Store::open(&path).load().unwrap().naming, crate::naming::Scheme::DateTitle);
}

#[test]
fn tab_goes_from_the_update_dropdown_to_its_button() {
    let (mut h, _) = window();
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    let mut seen = Vec::new();
    for _ in 0..10 {
        h.key_press(Key::Tab);
        h.run_steps(2);
        seen.push(focused_label(&h));
    }
    let at = seen.iter().position(|l| l == "Check for updates when the app starts").expect("Tab reaches the dropdown");
    assert_eq!(seen[at + 1], "Check for updates now");
}

#[test]
fn a_new_version_found_at_startup_is_offered() {
    let (mut h, script) = window();
    let newer = crate::update::Version::parse("999.0.0").unwrap();
    h.state_mut().as_mut().unwrap().update_checked(Ok(Some(newer)), false);
    h.run_steps(2);
    assert_eq!(script.asked.borrow().as_slice(), ["Update available"]);
    // Declining the dialog leaves the news in the status bar and a link on the Settings tab.
    let current = crate::update::Version::current();
    assert_eq!(
        status(&h),
        format!(
            "Version 999.0.0 of Podcast Downloader is available. You have {current}. The Updates section of the \
             Settings tab has a link to download it."
        )
    );
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    h.get_by(|n| n.role() == Role::Link && n.label().as_deref() == Some("Download version 999.0.0 from GitHub"));
}

#[test]
fn a_failed_check_at_startup_says_nothing_but_one_asked_for_does() {
    let (mut h, _) = window();
    h.state_mut().as_mut().unwrap().update_checked(Err("GitHub could not be reached.".to_owned()), false);
    assert_eq!(status(&h), "Ready.");
    h.state_mut().as_mut().unwrap().update_checked(Err("GitHub could not be reached.".to_owned()), true);
    assert_eq!(status(&h), "Could not check for updates. GitHub could not be reached.");
    assert!(app(&h).status.error);
}

#[test]
fn podcasts_with_the_same_title_and_an_opml_file_opened_again_are_both_handled() {
    let feed = |file: &str| {
        format!(
            r#"<rss><channel><title>Show</title><item><title>Only</title>
<pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate><enclosure url="/{file}" type="audio/mpeg"/></item></channel></rss>"#
        )
        .into_bytes()
    };
    let address = serve(|_| {
        vec![
            ("/a.xml", "application/rss+xml", feed("a.mp3")),
            ("/b.xml", "application/rss+xml", feed("b.mp3")),
            ("/a.mp3", "audio/mpeg", b"from a".to_vec()),
            ("/b.mp3", "audio/mpeg", b"from b".to_vec()),
        ]
    });
    let dir = tempfile::tempdir().unwrap();
    let opml = dir.path().join("feeds.opml");
    let outline = |file: &str| format!(r#"<outline text="Show" xmlUrl="{address}/{file}"/>"#);
    std::fs::write(&opml, format!("<opml><body>{}</body></opml>", outline("a.xml"))).unwrap();
    let out = dir.path().join("out");

    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml.clone());
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    // The second podcast is added to the file, which is opened again.
    std::fs::write(&opml, format!("<opml><body>{}{}</body></opml>", outline("a.xml"), outline("b.xml"))).unwrap();
    script.files.borrow_mut().push_back(opml.clone());
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    assert_eq!(
        status(&h),
        "feeds.opml lists 2 podcasts, 1 of them new, now added to your podcasts. Press Download All to download the \
         ticked ones."
    );

    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(status(&h), "Finished. Downloaded 2 episodes, 0 already downloaded.");
    assert_eq!(script.asked.borrow().last().map(String::as_str), Some("Downloads finished"));
    assert_eq!(script.questions.borrow().last().map(String::as_str), Some(status(&h).as_str()));
    assert_eq!(std::fs::read(out.join("Show").join("05-03-24-08-00.mp3")).unwrap(), b"from a");
    assert_eq!(std::fs::read(out.join("Show (2)").join("05-03-24-08-00.mp3")).unwrap(), b"from b");
}

#[test]
fn saying_no_to_the_estimate_downloads_nothing() {
    let feed = r#"<rss><channel><title>Show</title><item><title>Only</title>
<pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate><enclosure url="/a.mp3" length="2500000" type="audio/mpeg"/></item>
</channel></rss>"#;
    let address = serve(|_| {
        vec![("/a.xml", "application/rss+xml", feed.as_bytes().to_vec()), ("/a.mp3", "audio/mpeg", b"a".to_vec())]
    });
    let dir = tempfile::tempdir().unwrap();
    let opml = write_opml(dir.path(), &[("Show", format!("{address}/a.xml"))]);
    let out = dir.path().join("out");
    let record = dir.path().join("output.log");

    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    h.state_mut().as_mut().unwrap().set_output_log(record.clone());
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(*script.asked.borrow().last().unwrap(), "Download podcasts?");
    assert!(script.questions.borrow().last().unwrap().starts_with("There is 1 episode to download, 2 MB in all."));
    assert_eq!(status(&h), "Nothing was downloaded.");
    assert!(!out.join("Show").exists());
    assert!(!record.exists(), "a run that never started isn't recorded");
}

#[test]
fn a_feed_that_cant_be_read_is_mentioned_even_if_nothing_is_downloaded() {
    let feed = r#"<rss><channel><title>Show</title><item><title>Only</title>
<pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate><enclosure url="/a.mp3" length="2500000" type="audio/mpeg"/></item>
</channel></rss>"#;
    let address = serve(|_| {
        vec![("/a.xml", "application/rss+xml", feed.as_bytes().to_vec()), ("/a.mp3", "audio/mpeg", b"a".to_vec())]
    });
    let dir = tempfile::tempdir().unwrap();
    let opml =
        write_opml(dir.path(), &[("Show", format!("{address}/a.xml")), ("Gone", format!("{address}/missing.xml"))]);

    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    h.state_mut().as_mut().unwrap().set_folder(dir.path().join("out"));
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    let question = script.questions.borrow().last().unwrap().clone();
    assert!(question.contains("1 feed could not be read, so its episodes aren't counted."), "{question}");
    assert_eq!(
        status(&h),
        "Nothing was downloaded. 1 feed could not be read. The debug log, named on the Settings tab, says which."
    );
}

/// Presses Tab until `label` has the focus.
fn tab_to(h: &mut Window, label: &str) {
    for _ in 0..40 {
        if focused_label(h) == label {
            return;
        }
        h.key_press(Key::Tab);
        h.run_steps(2);
    }
    panic!("Tab never reached {label}");
}

/// Whether the checkbox named `label` is ticked, as screen readers are told.
fn ticked(h: &Window, label: &str) -> bool {
    let checkbox = h.get_by(|n| n.role() == Role::CheckBox && n.label().as_deref() == Some(label));
    checkbox.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// Writes an OPML file listing `podcasts`, as (title, feed address), and returns its path.
fn write_opml(dir: &Path, podcasts: &[(&str, String)]) -> PathBuf {
    let outlines: String =
        podcasts.iter().map(|(title, url)| format!(r#"<outline text="{title}" xmlUrl="{url}"/>"#)).collect();
    let path = dir.join("feeds.opml");
    std::fs::write(&path, format!("<opml><body>{outlines}</body></opml>")).unwrap();
    path
}

#[test]
fn only_the_ticked_podcasts_are_downloaded() {
    let feed = |file: &str| {
        format!(
            r#"<rss><channel><title>Show</title><item><title>Only</title>
<pubDate>Tue, 05 Mar 2024 08:00:00 GMT</pubDate><enclosure url="/{file}" type="audio/mpeg"/></item></channel></rss>"#
        )
        .into_bytes()
    };
    let address = serve(|_| {
        vec![
            ("/a.xml", "application/rss+xml", feed("a.mp3")),
            ("/b.xml", "application/rss+xml", feed("b.mp3")),
            ("/a.mp3", "audio/mpeg", b"from a".to_vec()),
            ("/b.mp3", "audio/mpeg", b"from b".to_vec()),
        ]
    });
    let dir = tempfile::tempdir().unwrap();
    let opml = write_opml(dir.path(), &[("Alpha", format!("{address}/a.xml")), ("Beta", format!("{address}/b.xml"))]);
    let out = dir.path().join("out");

    let (mut h, script) = window();
    h.get_by(|n| {
        n.role() == Role::Label
            && n.value().as_deref() == Some("None yet. Choose an OPML file to add the podcasts in it.")
    });
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    assert!(ticked(&h, "Alpha") && ticked(&h, "Beta"), "new podcasts start ticked");

    // Unticked from the keyboard, after the buttons above.
    tab_to(&mut h, "Alpha");
    h.key_press(Key::Space);
    h.run_steps(2);
    assert!(!ticked(&h, "Alpha"));
    assert_eq!(focused_label(&h), "Alpha", "the focus stays on the checkbox");

    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(status(&h), "Finished. Downloaded 1 episode, 0 already downloaded.");
    assert_eq!(files_in(&out), ["Beta"]);

    tab_to(&mut h, "Beta");
    h.key_press(Key::Space);
    h.run_steps(2);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    assert_eq!(status(&h), "No podcasts are ticked. Tick the ones to download first.");
    assert!(app(&h).status.error);
}

#[test]
fn the_podcasts_and_whether_they_are_ticked_are_kept_between_runs() {
    let dir = tempfile::tempdir().unwrap();
    let opml = write_opml(dir.path(), &[("Alpha", "https://e.com/a".into()), ("Beta", "https://e.com/b".into())]);
    let settings_path = dir.path().join("settings.json");
    let library_path = dir.path().join("podcasts.db");
    // As left by an early, unreleased version: an OPML file chosen, and no database yet.
    let settings = Settings { opml_path: Some(opml), ..Settings::default() };
    Store::open(&settings_path).save(&settings).unwrap();

    let (mut h, _) = window_with(Store::open(&settings_path), Library::open(&library_path).unwrap());
    assert!(ticked(&h, "Alpha") && ticked(&h, "Beta"), "the OPML file used last is added");
    tab_to(&mut h, "Beta");
    h.key_press(Key::Space);
    h.run_steps(2);
    drop(h);

    let (h, _) = window_with(Store::open(&settings_path), Library::open(&library_path).unwrap());
    assert!(ticked(&h, "Alpha"));
    assert!(!ticked(&h, "Beta"), "unticked last time");
    drop(h);

    // Every podcast removed: the OPML file used last isn't added again.
    let library = Library::open(&library_path).unwrap();
    for podcast in library.podcasts().unwrap() {
        library.remove(podcast.id).unwrap();
    }
    let (h, _) = window_with(Store::open(&settings_path), library);
    h.get_by(|n| {
        n.role() == Role::Label
            && n.value().as_deref() == Some("None yet. Choose an OPML file to add the podcasts in it.")
    });
}

#[test]
fn podcasts_with_the_same_title_are_told_apart() {
    let dir = tempfile::tempdir().unwrap();
    let opml = write_opml(
        dir.path(),
        &[("Show", "https://e.com/a".into()), ("Show", "https://e.com/b".into()), ("Other", "https://e.com/c".into())],
    );
    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    assert!(ticked(&h, "Show (https://e.com/a)") && ticked(&h, "Show (https://e.com/b)") && ticked(&h, "Other"));
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    h.get_by(|n| n.role() == Role::Link && n.label().as_deref() == Some("Remove Show (https://e.com/b)"));
    h.get_by(|n| n.role() == Role::Link && n.label().as_deref() == Some("Remove Other"));
}

#[test]
fn the_podcasts_tab_has_a_table_and_removes_a_podcast_after_asking() {
    let dir = tempfile::tempdir().unwrap();
    let opml = write_opml(
        dir.path(),
        &[("Alpha", "https://e.com/a".into()), ("Beta", "https://e.com/b".into()), ("Gamma", "https://e.com/c".into())],
    );
    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    assert_eq!(focused_label(&h), "Podcasts");

    let table = h.get_by(|n| n.role() == Role::Table && n.label().as_deref() == Some("Your podcasts"));
    let rows: Vec<_> = table.query_all_by(|n| n.role() == Role::Row).collect();
    assert_eq!(rows.len(), 4, "a header row and a row for each podcast");
    let headers: Vec<String> = rows[0]
        .query_all_by(|n| n.role() == Role::ColumnHeader)
        .map(|n| n.query_by_role(Role::Label).and_then(|l| l.value()).unwrap_or_default())
        .collect();
    assert_eq!(headers, ["Podcast", "Options", "Remove"]);
    let cells: Vec<_> = rows[2].query_all_by(|n| n.role() == Role::Cell).collect();
    assert_eq!(cells.len(), 3);
    cells[0].get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some("Beta"));
    rows[2].get_by(|n| n.role() == Role::Link && n.label().as_deref() == Some("Remove Beta"));

    // The table is at the top of the tab, straight after the line above it,
    // with each row straight after the one before.
    let intro = h.get_by(|n| n.role() == Role::Label && n.value().is_some_and(|v| v.starts_with("3 podcasts in")));
    let intro = intro.accesskit_node().bounding_box().unwrap();
    let tops: Vec<f64> = ["Podcast", "Alpha", "Beta", "Gamma"]
        .iter()
        .map(|text| {
            let label = h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some(text));
            label.accesskit_node().bounding_box().unwrap().y0
        })
        .collect();
    assert!(tops[0] - intro.y1 < 20.0, "the header row is just below the line above it, not at {}", tops[0]);
    for pair in tops.windows(2) {
        assert!(pair[1] - pair[0] < 60.0, "the rows are next to each other: {tops:?}");
    }

    // Declined, then accepted.
    tab_to(&mut h, "Remove Beta");
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(*script.asked.borrow().last().unwrap(), "Remove podcast?");
    assert_eq!(status(&h), "Beta is still in your podcasts.");
    script.answers.borrow_mut().push_back(true);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(status(&h), "Removed Beta. Episodes already downloaded are still in its folder.");
    assert_eq!(focused_label(&h), "Remove Gamma", "the focus goes to the next podcast");
    assert!(h.query_by(|n| n.role() == Role::CheckBox && n.label().as_deref() == Some("Beta")).is_none());

    // The last in the table: the focus goes to the one before.
    script.answers.borrow_mut().push_back(true);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(focused_label(&h), "Remove Alpha");
    script.answers.borrow_mut().push_back(true);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(focused_label(&h), "Podcasts", "none left, so the focus goes to the tab");
    h.get_by(|n| {
        n.role() == Role::Label
            && n.value().as_deref()
                == Some("None yet. Choose an OPML file on the General tab to add the podcasts in it.")
    });
}

/// Settings kept under a path that is a file, so saving them always fails.
fn unsaveable_store(dir: &Path) -> Store {
    let blocker = dir.join("not a folder");
    std::fs::write(&blocker, "").unwrap();
    Store::open(&blocker.join("settings.json"))
}

#[test]
fn damaged_settings_are_copied_before_they_are_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, "{\"naming\": ").unwrap();
    let (mut h, _) = window_with(Store::open(&path), Library::in_memory().unwrap());
    let copy = dir.path().join("settings.damaged.json");
    let said = status(&h);
    assert!(said.ends_with(&format!("A copy of the damaged file is kept in {}.", copy.display())), "{said}");
    h.state_mut().as_mut().unwrap().set_folder(dir.path().join("out"));
    assert!(Store::open(&path).load().is_ok(), "replaced by the change");
    assert_eq!(std::fs::read_to_string(copy).unwrap(), "{\"naming\": ");
}

#[test]
fn settings_that_cant_be_saved_are_reported_with_the_change() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script) = window_with(unsaveable_store(dir.path()), Library::in_memory().unwrap());
    let out = dir.path().join("out");
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    h.run_steps(2);
    let said = status(&h);
    let start = format!("Episodes will be downloaded into {}. Your settings could not be saved", out.display());
    assert!(said.starts_with(&start), "{said}");
    assert!(app(&h).status.error);
    assert_eq!(script.sounds.borrow().last(), Some(&Sound::Failure));
}

#[test]
fn download_all_says_first_that_the_folder_wasnt_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = Library::in_memory().unwrap();
    // A feed that isn't there, so the downloads end quickly.
    let feed = format!("{}/missing.xml", serve(|_| Vec::new()));
    library.add(&[crate::opml::Podcast { title: "Show".into(), feed_url: feed }]).unwrap();
    let (mut h, script) = window_with(unsaveable_store(dir.path()), library);
    let out = dir.path().join("out");
    h.state_mut().as_mut().unwrap().general.folder_input = out.display().to_string();

    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    let said = status(&h);
    assert!(said.ends_with(&format!("Press Download All again to download into {} anyway.", out.display())), "{said}");
    assert!(app(&h).general.job.is_none(), "nothing starts until the error has been heard");

    // Pressed again, it downloads; the missing feed is the only problem.
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(*script.asked.borrow().last().unwrap(), "Downloads finished, with problems");
    assert!(status(&h).starts_with("Finished."), "{}", status(&h));
}

#[test]
fn named_by_title_a_new_episode_is_downloaded_once_an_old_one_drops_off() {
    let item = |day: u8| {
        format!(
            r#"<item><title>News</title><guid>{day}</guid><pubDate>0{day} Mar 2024 08:00:00 GMT</pubDate>
<enclosure url="/{day}.mp3" type="audio/mpeg"/></item>"#
        )
    };
    let feed = move |days: [u8; 2]| {
        format!("<rss><channel><title>Show</title>{}{}</channel></rss>", item(days[0]), item(days[1])).into_bytes()
    };
    let address = serve(move |_| {
        vec![
            ("/monday.xml", "application/rss+xml", feed([5, 4])),
            ("/tuesday.xml", "application/rss+xml", feed([6, 5])),
            ("/4.mp3", "audio/mpeg", b"4".to_vec()),
            ("/5.mp3", "audio/mpeg", b"5".to_vec()),
            ("/6.mp3", "audio/mpeg", b"6".to_vec()),
        ]
    });
    let dir = tempfile::tempdir().unwrap();
    let (settings_path, library_path) = (dir.path().join("settings.json"), dir.path().join("podcasts.db"));
    let out = dir.path().join("out");
    let settings = Settings { download_dir: out.clone(), naming: crate::naming::Scheme::Title, ..Settings::default() };
    Store::open(&settings_path).save(&settings).unwrap();

    for (feed, done) in [
        ("monday.xml", "Finished. Downloaded 2 episodes, 0 already downloaded."),
        ("tuesday.xml", "Finished. Downloaded 1 episode, 1 already downloaded."),
    ] {
        // The podcast has moved to another address, but keeps its folder.
        let mut library = Library::open(&library_path).unwrap();
        for podcast in library.podcasts().unwrap() {
            library.remove(podcast.id).unwrap();
        }
        library.add(&[crate::opml::Podcast { title: "Show".into(), feed_url: format!("{address}/{feed}") }]).unwrap();
        let (mut h, script) = window_with(Store::open(&settings_path), library);
        script.answers.borrow_mut().push_back(true);
        shortcut(&mut h, Modifiers::COMMAND, Key::D);
        wait_until_finished(&mut h);
        assert_eq!(status(&h), done);
    }
    let read = |name: &str| std::fs::read_to_string(out.join("Show").join(name)).unwrap();
    assert_eq!([read("News.mp3"), read("News (2).mp3"), read("News (3).mp3")], ["4", "5", "6"]);
}

/// Moves to the button named `label` with Tab and presses it.
fn press(h: &mut Window, label: &str) {
    tab_to(h, label);
    h.key_press(Key::Enter);
    h.run_steps(3);
}

/// Whether `text` is shown as a line of plain text.
fn shows(h: &Window, text: &str) -> bool {
    h.query_by(|n| n.role() == Role::Label && n.live() == Live::Off && n.value().as_deref() == Some(text)).is_some()
}

/// A window on the Playback tab, whose one podcast has two episodes that aren't
/// in the record, a and b, and an unfinished one.
fn playback_window(dir: &Path) -> (Window, Script) {
    let mut library = Library::in_memory().unwrap();
    library.add(&[crate::opml::Podcast { title: "Show".into(), feed_url: "https://e.com/feed".into() }]).unwrap();
    let show = dir.join("Show");
    std::fs::create_dir(&show).unwrap();
    for name in ["a.mp3", "b.mp3", "c.mp3.part"] {
        std::fs::write(show.join(name), b"x").unwrap();
    }
    let (mut h, script) = window_with(Store::in_memory(), library);
    h.state_mut().as_mut().unwrap().settings.download_dir = dir.to_owned();
    shortcut(&mut h, Modifiers::COMMAND, Key::Num4);
    assert_eq!(focused_label(&h), "Playback");
    (h, script)
}

#[test]
fn an_episode_is_played_paused_moved_through_and_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script) = playback_window(dir.path());
    assert!(shows(&h, "Nothing is playing."));
    press(&mut h, "Pause");
    assert_eq!(status(&h), "Nothing is playing. Choose an episode and press Play first.");

    press(&mut h, "Play");
    assert_eq!(status(&h), "Playing a.");
    assert_eq!(script.audio.borrow().path, Some(dir.path().join("Show").join("a.mp3")));
    script.audio.borrow_mut().position = Duration::from_secs(65);
    h.run_steps(2);
    assert!(shows(&h, "Playing: a, 1:05 of 1:01:40."));

    press(&mut h, "Forward 30 seconds");
    assert_eq!(status(&h), "Forward to 1:35.");
    press(&mut h, "Pause");
    assert_eq!(status(&h), "Paused at 1:35.");
    assert!(script.audio.borrow().paused);
    press(&mut h, "Back 10 seconds");
    assert_eq!(status(&h), "Back to 1:25.");
    assert!(script.audio.borrow().paused, "moving doesn't start it again");
    press(&mut h, "Play");
    assert!(!script.audio.borrow().paused);
    assert_eq!(script.audio.borrow().position, Duration::from_secs(85), "it carries on from the same place");

    // Never before the beginning.
    script.audio.borrow_mut().position = Duration::from_secs(4);
    press(&mut h, "Back 10 seconds");
    assert_eq!(status(&h), "Back to 0:00.");

    press(&mut h, "Stop");
    assert_eq!(status(&h), "Stopped a.");
    assert_eq!(script.audio.borrow().path, None);
}

#[test]
fn choosing_another_episode_leaves_the_first_playing_until_play_is_pressed() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script) = playback_window(dir.path());
    press(&mut h, "Play");
    tab_to(&mut h, "Episode, newest first");
    // The unfinished download isn't listed, so b is the last.
    h.key_press(Key::End);
    h.run_steps(3);
    assert!(shows(&h, "Playing: a, 0:00 of 1:01:40."));
    press(&mut h, "Play");
    assert_eq!(status(&h), "Playing b.");
    assert_eq!(script.audio.borrow().path, Some(dir.path().join("Show").join("b.mp3")));
}

#[test]
fn the_end_of_an_episode_is_noticed_on_any_tab() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script) = playback_window(dir.path());
    press(&mut h, "Play");
    shortcut(&mut h, Modifiers::COMMAND, Key::Num1);
    assert!(app(&h).playback.playing.is_some(), "it carries on on another tab");
    script.audio.borrow_mut().finished = true;
    h.run_steps(2);
    assert_eq!(status(&h), "Finished playing a.");

    // Moving forward past the end finishes it too, wherever the file said the end was.
    shortcut(&mut h, Modifiers::COMMAND, Key::Num4);
    press(&mut h, "Play");
    script.audio.borrow_mut().position = EPISODE_LENGTH - Duration::from_secs(5);
    press(&mut h, "Forward 30 seconds");
    assert_eq!(status(&h), "Finished playing a.");
}

#[test]
fn an_episode_carries_on_from_the_same_place_after_the_device_goes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script) = playback_window(dir.path());
    press(&mut h, "Play");
    script.audio.borrow_mut().position = Duration::from_secs(100);
    script.audio.borrow_mut().lost = true;
    h.run_steps(2);
    assert_eq!(status(&h), "Paused, because the audio output device stopped working. Press Play to carry on.");
    assert!(shows(&h, "Paused: a, 1:40 of 1:01:40."));
    press(&mut h, "Play");
    assert_eq!(script.audio.borrow().position, Duration::from_secs(100));
    assert!(app(&h).playback.playing.as_ref().is_some_and(|p| !p.paused));
}

#[test]
fn an_episode_that_has_gone_is_an_error_and_leaves_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, _) = playback_window(dir.path());
    std::fs::remove_file(dir.path().join("Show").join("a.mp3")).unwrap();
    press(&mut h, "Play");
    assert_eq!(status(&h), "a could not be played. The file could not be opened.");
    press(&mut h, "Play");
    assert_eq!(status(&h), "Playing b.");
}

/// Two episodes of a podcast whose folder is `Show`.
fn two_episodes() -> [crate::feed::Episode; 2] {
    [("Old", 5), ("New", 6)].map(|(title, day)| crate::feed::Episode {
        title: title.into(),
        url: format!("https://e.com/{day}.mp3"),
        guid: None,
        mime: None,
        date: Some(crate::feed::PubDate { year: 2024, month: 3, day, seconds: 0 }),
        length: None,
    })
}

/// Records and makes the file of each episode, as downloading them does.
fn download_into(show: &Path, library: &Library) {
    let records = library.records().unwrap();
    for mut waiting in
        records.sort_out(&two_episodes(), show, crate::naming::Scheme::DateTime, |_| true).unwrap().waiting
    {
        records.save(&mut waiting.record, show).unwrap();
        std::fs::write(show.join(&waiting.record.file_name), b"x").unwrap();
    }
}

#[test]
fn an_episode_renamed_by_download_all_carries_on() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("podcasts.db");
    let mut library = Library::open(&database).unwrap();
    library.add(&[crate::opml::Podcast { title: "Show".into(), feed_url: "https://e.com/feed".into() }]).unwrap();
    let show = dir.path().join("Show");
    std::fs::create_dir(&show).unwrap();
    download_into(&show, &library);
    let (mut h, script) = window_with(Store::in_memory(), library);
    h.state_mut().as_mut().unwrap().settings.download_dir = dir.path().to_owned();
    shortcut(&mut h, Modifiers::COMMAND, Key::Num4);
    tab_to(&mut h, "Episode, newest first");
    h.key_press(Key::End);
    h.run_steps(3);
    press(&mut h, "Play");
    assert_eq!(status(&h), "Playing Old (2024-03-05).");

    let rename = |scheme| {
        let records = Library::open(&database).unwrap().records().unwrap();
        records.sort_out(&two_episodes(), &show, scheme, |_| true).unwrap();
    };
    rename(crate::naming::Scheme::Title);
    press(&mut h, "Forward 30 seconds");
    assert_eq!(status(&h), "Forward to 0:30.");
    assert_eq!(script.audio.borrow().path, Some(show.join("Old.mp3")));

    // Paused, renamed again and listed again, it is still the one chosen.
    press(&mut h, "Pause");
    rename(crate::naming::Scheme::DateTitle);
    shortcut(&mut h, Modifiers::COMMAND, Key::Num4);
    press(&mut h, "Play");
    assert_eq!(status(&h), "Playing Old (2024-03-05).");
    assert_eq!(script.audio.borrow().position, Duration::from_secs(30), "it carries on from the same place");
}

#[test]
fn recorded_episodes_are_listed_by_title_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(&dir.path().join("podcasts.db")).unwrap();
    let show = dir.path().join("Show");
    std::fs::create_dir(&show).unwrap();
    download_into(&show, &library);
    std::fs::write(show.join("Other.mp3"), b"x").unwrap();
    let names: Vec<String> = playback_tab::downloaded(&library, &show).into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, ["New (2024-03-06)", "Old (2024-03-05)", "Other"]);
}

/// Changes the choice in the dropdown called `label` by pressing `key`.
fn press_in_dropdown(h: &mut Window, label: &str, key: Key) {
    h.get_by(|n| n.role() == Role::ComboBox && n.label().as_deref() == Some(label)).focus();
    h.run_steps(2);
    h.key_press(key);
    h.run_steps(3);
}

#[test]
fn the_language_changes_at_once_and_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let store = || Store::open(&dir.path().join("settings.json"));
    let (mut h, _) = window_with(store(), Library::in_memory().unwrap());
    assert_eq!(h.root().accesskit_node().language(), Some("en"));
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    // The last in the list is French.
    press_in_dropdown(&mut h, "Language of the app", Key::End);
    assert_eq!(status(&h), "L’application est maintenant en français.");
    assert_eq!(focused_label(&h), "Langue de l’application", "the focus stays on the dropdown");
    h.get_by(|n| n.role() == Role::Tab && n.label().as_deref() == Some("Paramètres"));
    assert_eq!(h.root().accesskit_node().language(), Some("fr"), "for screen readers");
    drop(h);

    // The next time the app starts it is in French throughout.
    crate::i18n::set_language(None);
    let (mut h, _) = window_with(store(), Library::in_memory().unwrap());
    assert_eq!(status(&h), "Prêt.");
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    assert_eq!(status(&h), "Choisissez d’abord un fichier OPML de flux de podcasts.");

    // Back to the computer's language, which is English in the tests.
    shortcut(&mut h, Modifiers::COMMAND, Key::Num3);
    press_in_dropdown(&mut h, "Langue de l’application", Key::Home);
    assert_eq!(status(&h), "The app is now in English.");
    assert_eq!(store().load().unwrap().language, None);
}

#[test]
fn every_tab_opens_in_every_language_in_the_smallest_window() {
    let (mut h, _) = window();
    h.set_size(egui::vec2(560.0, 420.0));
    for language in crate::i18n::Language::ALL {
        crate::i18n::set_language(Some(language));
        for tab in Tab::ALL {
            h.state_mut().as_mut().unwrap().switch_tab(tab);
            h.run_steps(3);
            let name = tab.name();
            assert_eq!(focused_label(&h), name);
            h.get_by(|n| n.role() == Role::Heading && n.label().as_deref() == Some(name.as_str()));
        }
    }
}

/// The pane only scrolls up and down, so a control wider than it, as with a
/// long translation, would have its end out of reach.
#[test]
fn every_control_fits_across_the_window_in_every_language() {
    let (mut h, _) = window();
    let mut too_wide = Vec::new();
    for width in [1000.0, 800.0, 560.0] {
        h.set_size(egui::vec2(width, 1200.0));
        for language in crate::i18n::Language::ALL {
            crate::i18n::set_language(Some(language));
            for tab in Tab::ALL {
                h.state_mut().as_mut().unwrap().switch_tab(tab);
                h.run_steps(4);
                let controls = [Role::Button, Role::CheckBox, Role::ComboBox, Role::Link, Role::Tab, Role::TextInput];
                for control in h.query_all_by(|n| controls.contains(&n.role())) {
                    let right = control.rect().max.x;
                    if right > width {
                        let name = control.accesskit_node().label().unwrap_or_default();
                        too_wide.push(format!("{language:?}, {width} wide: {name} ends at {right}"));
                    }
                }
            }
        }
    }
    assert!(too_wide.is_empty(), "{}", too_wide.join("\n"));
}

/// Windows labels them itself, in the language of the computer.
#[cfg(not(windows))]
#[test]
fn yes_and_no_are_in_the_apps_language() {
    crate::i18n::set_language(Some(crate::i18n::Language::German));
    let (buttons, yes) = yes_or_no();
    assert!(matches!(buttons, rfd::MessageButtons::OkCancelCustom(yes, no) if yes == "Ja" && no == "Nein"));
    assert_eq!(yes, rfd::MessageDialogResult::Custom("Ja".to_owned()));
}

/// A window whose one podcast, Show, has three episodes on a server, and the
/// folder they are downloaded into.
fn window_with_three_episodes(dir: &Path) -> (Window, Script, PathBuf) {
    let item = |day: u8| {
        format!(
            r#"<item><title>Day {day}</title><pubDate>{day} Mar 2024 08:00:00 GMT</pubDate>
<enclosure url="/{day}.mp3" type="audio/mpeg"/></item>"#
        )
    };
    let feed = format!("<rss><channel><title>Show</title>{}{}{}</channel></rss>", item(7), item(6), item(5));
    let address = serve(|_| {
        vec![
            ("/feed.xml", "application/rss+xml", feed.into_bytes()),
            ("/5.mp3", "audio/mpeg", b"five".to_vec()),
            ("/6.mp3", "audio/mpeg", b"six".to_vec()),
            ("/7.mp3", "audio/mpeg", b"seven".to_vec()),
        ]
    });
    let opml = write_opml(dir, &[("Show", format!("{address}/feed.xml"))]);
    let (mut h, script) = window();
    script.files.borrow_mut().push_back(opml);
    shortcut(&mut h, Modifiers::COMMAND, Key::O);
    let out = dir.join("out");
    h.state_mut().as_mut().unwrap().set_folder(out.clone());
    (h, script, out.join("Show"))
}

fn wait_until(h: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    let end = Instant::now() + Duration::from_secs(30);
    while !done(h) {
        assert!(Instant::now() < end, "{what} never happened");
        h.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    h.run_steps(2);
}

#[test]
fn chosen_episodes_are_downloaded_from_a_podcasts_options() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script, show) = window_with_three_episodes(dir.path());
    // Neither the podcast being unticked nor its date matters to episodes chosen.
    tab_to(&mut h, "Show");
    h.key_press(Key::Space);
    h.run_steps(2);
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    press(&mut h, "Options for Show");
    assert_eq!(focused_label(&h), "Back to your podcasts");
    wait_until(&mut h, "listing the episodes", |h| status(h) == "3 episodes listed, 0 already downloaded.");

    press(&mut h, "Download ticked episodes");
    assert_eq!(status(&h), "No episodes are ticked. Tick the ones to download first.");
    tab_to(&mut h, "Day 6 (06/03/2024)");
    h.key_press(Key::Space);
    h.run_steps(2);
    assert!(ticked(&h, "Day 6 (06/03/2024)") && !ticked(&h, "Day 7 (07/03/2024)"));
    assert!(shows(&h, "1 of 3 ticked."));
    script.answers.borrow_mut().push_back(true);
    press(&mut h, "Download ticked episodes");
    wait_until_finished(&mut h);
    assert_eq!(status(&h), "Finished. Downloaded 1 episode, 0 already downloaded.");
    assert_eq!(files_in(&show), ["06-03-24-08-00.mp3"]);

    // The list is brought up to date, without talking over how it went.
    wait_until(&mut h, "updating the list", |h| shows(h, "Day 6 (06/03/2024): already downloaded"));
    assert_eq!(status(&h), "Finished. Downloaded 1 episode, 0 already downloaded.");
    press(&mut h, "Tick all");
    assert!(shows(&h, "2 of 3 ticked."));
    press(&mut h, "Untick all");
    assert!(shows(&h, "0 of 3 ticked."));
    press(&mut h, "Back to your podcasts");
    assert_eq!(focused_label(&h), "Options for Show", "the focus goes back to the link");
}

#[test]
fn download_all_leaves_out_episodes_before_a_podcasts_date() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script, show) = window_with_three_episodes(dir.path());
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    press(&mut h, "Options for Show");
    wait_until(&mut h, "listing the episodes", |h| status(h) == "3 episodes listed, 0 already downloaded.");
    let date = |h: &Window| app(h).podcasts[0].since.map(crate::feed::PubDate::iso);
    let label = t!("since-label");
    let type_date = |h: &mut Window, text: &str| {
        tab_to(h, &label);
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.key_press(Key::Backspace);
        h.run_steps(2);
        if !text.is_empty() {
            h.event(egui::Event::Text(text.to_owned()));
        }
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
    };
    type_date(&mut h, "last week");
    assert_eq!(status(&h), "That isn't a date. Type the day, month and year, such as 05/03/2024.");
    assert_eq!(date(&h), None);
    // The day itself is included.
    type_date(&mut h, "6/3/24");
    assert_eq!(status(&h), "Download All will leave out episodes of Show published before 06/03/2024.");
    assert_eq!(app(&h).library.podcasts().unwrap()[0].since, app(&h).podcasts[0].since, "it is saved");
    press(&mut h, "Back to your podcasts");
    assert!(shows(&h, "Show (from 06/03/2024)"));

    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(status(&h), "Finished. Downloaded 2 episodes, 0 already downloaded.");
    assert_eq!(files_in(&show), ["06-03-24-08-00.mp3", "07-03-24-08-00.mp3"]);

    // Cleared, the rest are downloaded.
    press(&mut h, "Options for Show");
    wait_until(&mut h, "listing the episodes", |h| status(h) == "3 episodes listed, 2 already downloaded.");
    type_date(&mut h, "");
    assert_eq!(status(&h), "Download All will download every episode of Show.");
    assert_eq!(date(&h), None);
    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(status(&h), "Finished. Downloaded 1 episode, 2 already downloaded.");
}

#[test]
fn right_clicking_a_podcasts_name_opens_a_menu_on_both_tabs() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script, _) = window_with_three_episodes(dir.path());
    h.get_by(|n| n.role() == Role::CheckBox && n.label().as_deref() == Some("Show")).click_secondary();
    h.run_steps(3);
    assert!(ticked(&h, "Show"), "a right-click doesn't untick it");
    h.get_by_label("Only download from a date").click();
    h.run_steps(4);
    assert_eq!(app(&h).tab, Tab::Podcasts);
    assert_eq!(focused_label(&h), t!("since-label"));
    press(&mut h, "Back to your podcasts");

    let name = |h: &mut Window| {
        h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some("Show")).click_secondary();
        h.run_steps(3);
    };
    name(&mut h);
    h.get_by_label("Choose episodes to download").click();
    h.run_steps(4);
    assert_eq!(focused_label(&h), "Back to your podcasts");
    press(&mut h, "Back to your podcasts");
    name(&mut h);
    script.answers.borrow_mut().push_back(true);
    h.get_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Remove")).click();
    h.run_steps(4);
    assert!(app(&h).podcasts.is_empty());
}

/// Opens the options of a podcast whose feed can't be read,
/// then lists `count` episodes, as if it had been read.
fn window_listing(count: usize) -> Window {
    let mut library = Library::in_memory().unwrap();
    library.add(&[crate::opml::Podcast { title: "Show".into(), feed_url: "ftp://e.com/feed".into() }]).unwrap();
    let (mut h, _) = window_with(Store::in_memory(), library);
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    press(&mut h, "Options for Show");
    wait_until(&mut h, "failing to read the feed", |h| app(h).status.error);
    assert_eq!(status(&h), "The episodes could not be listed. The feed's address isn't a web address.");
    h.get_by_label("Try again");
    if count > 0 {
        let app = h.state_mut().as_mut().unwrap();
        app.list_episodes(false);
        let episode = |i: usize| crate::feed::Episode {
            title: format!("Episode {i}"),
            url: format!("https://e.com/{i}.mp3"),
            ..two_episodes()[0].clone()
        };
        let listing =
            crate::worker::Listing { episodes: (0..count).map(episode).collect(), downloaded: vec![false; count] };
        app.episodes_listed(app.podcasts_tab.requests, Ok(listing));
        h.run_steps(3);
    }
    h
}

#[test]
fn a_long_list_of_episodes_is_shown_a_hundred_at_a_time() {
    let mut h = window_listing(230);
    let checkboxes = |h: &Window| h.query_all_by(|n| n.role() == Role::CheckBox).count();
    assert_eq!(checkboxes(&h), 100);
    for (button, shown, first) in
        [("Show 100 more episodes", 200, "Episode 100"), ("Show 30 more episodes", 230, "Episode 200")]
    {
        h.get_by_label(button).focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(checkboxes(&h), shown);
        assert_eq!(focused_label(&h), format!("{first} (05/03/2024)"), "the focus goes to the first of them");
    }
}

#[test]
fn a_podcasts_options_fit_across_the_window_in_every_language() {
    let mut h = window_listing(120);
    let mut too_wide = Vec::new();
    for width in [1000.0, 560.0] {
        h.set_size(egui::vec2(width, 1200.0));
        for language in crate::i18n::Language::ALL {
            crate::i18n::set_language(Some(language));
            for options in [true, false] {
                let app = h.state_mut().as_mut().unwrap();
                let open = if options { None } else { app.podcasts_tab.options.take() };
                h.run_steps(4);
                let controls = [Role::Button, Role::CheckBox, Role::Link, Role::TextInput];
                for control in h.query_all_by(|n| controls.contains(&n.role())) {
                    let right = control.rect().max.x;
                    if right > width {
                        let name = control.accesskit_node().label().unwrap_or_default();
                        too_wide.push(format!("{language:?}, {width} wide: {name} ends at {right}"));
                    }
                }
                if open.is_some() {
                    h.state_mut().as_mut().unwrap().podcasts_tab.options = open;
                }
            }
        }
    }
    assert!(too_wide.is_empty(), "{}", too_wide.join("\n"));
}

/// A reply listing the two episodes of [`two_episodes`], the first without a
/// title or date.
fn two_listed(downloaded: [bool; 2]) -> Result<crate::worker::Listing, String> {
    let mut episodes = two_episodes().to_vec();
    episodes[0].title.clear();
    episodes[0].date = None;
    Ok(crate::worker::Listing { episodes, downloaded: downloaded.to_vec() })
}

#[test]
fn a_late_reply_doesnt_replace_a_newer_list_of_episodes() {
    let mut h = window_listing(0);
    let app = h.state_mut().as_mut().unwrap();
    app.list_episodes(false);
    let old = app.podcasts_tab.requests;
    app.set_info("Finished.");
    app.list_episodes(true);
    app.episodes_listed(old, two_listed([false, false]));
    app.episodes_listed(old + 1, two_listed([false, true]));
    app.episodes_listed(old, two_listed([false, false]));
    h.run_steps(3);
    assert!(shows(&h, "New (06/03/2024): already downloaded"));
    assert!(!ticked(&h, "Untitled episode"), "it has a name, and isn't ticked");
    assert_eq!(status(&h), "Finished.", "bringing the list up to date isn't announced");
}

#[test]
fn a_list_that_cant_be_brought_up_to_date_leaves_the_status_alone() {
    let mut h = window_listing(0);
    let app = h.state_mut().as_mut().unwrap();
    app.set_info("Finished.");
    app.list_episodes(true);
    wait_until(&mut h, "failing again", |h| h.query_by_label("Try again").is_some());
    assert_eq!(status(&h), "Finished.");
}

#[test]
fn the_focus_moves_on_when_its_episode_has_been_downloaded() {
    let mut h = window_listing(0);
    let list = |h: &mut Window, downloaded| {
        let app = h.state_mut().as_mut().unwrap();
        app.list_episodes(true);
        app.episodes_listed(app.podcasts_tab.requests, two_listed(downloaded));
        h.run_steps(4);
    };
    list(&mut h, [false, false]);
    tab_to(&mut h, "New (06/03/2024)");
    list(&mut h, [false, true]);
    assert_eq!(focused_label(&h), "Untitled episode");
    list(&mut h, [true, true]);
    assert_eq!(focused_label(&h), "Back to your podcasts", "none are left to tick");
}

#[test]
fn download_all_uses_a_date_typed_without_pressing_enter() {
    let dir = tempfile::tempdir().unwrap();
    let (mut h, script, show) = window_with_three_episodes(dir.path());
    shortcut(&mut h, Modifiers::COMMAND, Key::Num2);
    press(&mut h, "Options for Show");
    wait_until(&mut h, "listing the episodes", |h| status(h) == "3 episodes listed, 0 already downloaded.");
    tab_to(&mut h, &t!("since-label"));
    h.event(egui::Event::Text("soon".to_owned()));
    h.run_steps(2);
    shortcut(&mut h, Modifiers::COMMAND, Key::Num1);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    assert!(app(&h).general.job.is_none());
    assert_eq!(status(&h), "That isn't a date. Type the day, month and year, such as 05/03/2024.");
    assert_eq!(focused_label(&h), t!("since-label"));

    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("7/3/2024".to_owned()));
    h.run_steps(2);
    script.answers.borrow_mut().push_back(true);
    shortcut(&mut h, Modifiers::COMMAND, Key::D);
    wait_until_finished(&mut h);
    assert_eq!(files_in(&show), ["07-03-24-08-00.mp3"]);
}
