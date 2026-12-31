// Hide the console window on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod download;
mod feed;
mod i18n;
mod library;
mod logging;
mod naming;
mod opml;
mod output_log;
mod package;
mod player;
mod records;
mod settings;
mod sounds;
mod ui;
mod update;
mod worker;

use std::process::ExitCode;

use i18n::t;

/// The app's name, as the window, the installers and the README give it.
pub const APP_TITLE: &str = "Podcast Downloader";

/// The executable's name, as installed and typed: `audioseek`, from the
/// `[[bin]]` in Cargo.toml. It is also this crate's name, so log targets start with it.
pub const BIN_NAME: &str = env!("CARGO_CRATE_NAME");

const USAGE: &str = "Podcast Downloader

Usage:
  audioseek                     Start the application
  audioseek --version           Print the version
  audioseek --help              Print this help
  audioseek --package-macos DIR Build an ad hoc signed installer package (.pkg) in DIR (macOS)
  audioseek --package-deb DIR   Build a .deb package in DIR (Linux)
  audioseek --package-msi DIR   Build an .msi installer in DIR (Windows; needs the WiX Toolset)";

/// Release builds on Windows are GUI programs with no console, so `--version`
/// and `--help` would print nothing. Attach to the console of the command prompt
/// that started us, if there is one, so their output shows up.
#[cfg(all(windows, not(debug_assertions)))]
fn attach_parent_console() {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    // SAFETY: AttachConsole takes a process id and has no other preconditions;
    // failure (no parent console, or one already attached) is harmless.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(all(windows, not(debug_assertions)))]
    if !args.is_empty() {
        attach_parent_console();
    }
    match args.first().map(String::as_str) {
        None => run_gui(),
        Some("--version" | "-V") => {
            println!("{BIN_NAME} {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        #[cfg(target_os = "macos")]
        Some("--package-macos") => package(args.get(1)),
        #[cfg(all(unix, not(target_os = "macos")))]
        Some("--package-deb") => package(args.get(1)),
        #[cfg(windows)]
        Some("--package-msi") => package(args.get(1)),
        Some(other) => {
            eprintln!("Unknown option: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn package(dir: Option<&String>) -> ExitCode {
    let dir = std::path::PathBuf::from(dir.map_or("dist", String::as_str));
    match package::build(&dir) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Packaging failed: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run_gui() -> ExitCode {
    // First, so that any problem below is described in the right language.
    let store = settings::Store::open(&settings::Store::default_path());
    i18n::set_language(store.load().ok().and_then(|s| s.language));
    // If the log can't be started, the app still runs and the status bar says so.
    let mut problems = Vec::new();
    if let Err(e) = logging::init(&settings::data_dir()) {
        problems.push(t!("log-unstarted", error = format!("{e:#}")));
    }
    log::info!("Starting {APP_TITLE} {} in {:?}", env!("CARGO_PKG_VERSION"), i18n::current());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            // Matches StartupWMClass in the .desktop file (src/package/linux.rs).
            .with_app_id(BIN_NAME)
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([560.0, 420.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        APP_TITLE,
        options,
        Box::new(move |cc| {
            let library = open_library(&mut problems);
            let dialogs = Box::new(ui::NativeDialogs);
            let audio = Box::new(player::Speakers::default());
            let mut app = ui::App::new(&cc.egui_ctx, store, library, dialogs, audio, problems.join(" "));
            // Here rather than in App::new, so that tests never reach GitHub.
            app.check_for_updates_at_startup();
            // And so that they never write to the real download record.
            app.set_output_log(settings::data_dir().join(output_log::OUTPUT_FILE));
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => {
            log::info!("Exited normally");
            ExitCode::SUCCESS
        }
        Err(e) => {
            log::error!("Exited with error: {e}");
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// The list of podcasts. If its file can't be opened, one that lasts until the
/// app closes is used instead, and the status bar says so.
fn open_library(problems: &mut Vec<String>) -> library::Library {
    let path = settings::data_dir().join(library::DATABASE_FILE);
    library::Library::open(&path).unwrap_or_else(|e| {
        log::error!("Could not open the list of podcasts: {e:#}");
        problems.push(t!("library-unopened", error = format!("{e:#}")));
        library::Library::in_memory().expect("SQLite can always make a database in memory")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_called_audioseek() {
        assert_eq!(BIN_NAME, "audioseek");
        assert!(USAGE.lines().skip(3).all(|line| line.trim_start().starts_with(BIN_NAME)), "{USAGE}");
    }
}
