# Podcast Downloader

An accessible desktop app that reads an OPML file of podcast feeds and
downloads every episode of every podcast in it. Its window works the same way
as Common Speech Output (speechout): tabs down the left, a status bar that
screen readers announce, full keyboard control, sounds, and a Standard or High
Contrast appearance.

## Using it

1. Export your subscriptions from your podcast app as an OPML file.
2. On the General tab, choose the OPML file and the folder to download into.
   The podcasts in it are added to your podcasts, each with a checkbox, ticked.
3. Untick any podcasts you don't want, then press **Download All**.
4. The app reads every feed, then asks before it starts: it says how many
   episodes there are to download, how big they are, and how long they are
   likely to take. To work that out it downloads the start of one episode for
   a few seconds to measure your connection. Sizes come from the feeds; an
   episode whose feed gives no size is counted as the same size as the others.
5. When the downloads end, a box says how many episodes were downloaded, how
   many were already there, and whether any failed.

The app remembers your podcasts, and which are ticked, between runs. Opening
another OPML file, or the same one after adding to it, adds the podcasts that
are new and leaves the rest as they are. The Podcasts tab has a table of them
all, each with an **Options** link and a **Remove** link. Removing a podcast
asks first, and leaves the episodes already downloaded where they are.

### Choosing episodes, or a date to start from

Right-click a podcast's name, on the General or Podcasts tab, for a menu with
**Choose episodes to download**, **Only download from a date** and **Remove**.
From the keyboard, the **Options** link beside each podcast on the Podcasts tab
opens the same options.

- **Choose Episodes** lists every episode in the podcast's feed, newest first, a
  hundred at a time. Tick the ones you want and press **Download ticked
  episodes**. They are downloaded once, whatever the podcast's date, and whether
  or not it is ticked on the General tab. **Download All** still downloads the
  rest of a podcast that is ticked there, so untick it if you only want the
  episodes you choose.
- **Only Download from a Date** has **Download All** leave out the podcast's
  episodes published before a date, now and in future. Type it as day, month and
  year, such as `05/03/2024`. Episodes on the day itself are included, and so are
  any whose feed gives no date. Clear the date to download every episode again.
  Episodes already downloaded are never deleted.

### Files and folders

Each podcast gets its own folder, and each episode is named by its publication
date and time unless you choose otherwise: day, month, two-digit year, hour (24-hour clock) and minute,
such as `05-03-24-14-30.mp3`. A second episode at the same minute is
`05-03-24-14-30 (2).mp3`. An episode whose feed
gives no time of day is named as at midnight, `00-00`. Episodes without a date
are named `Undated - <title>`. The date and time are the ones the feed gives,
in its own time zone.

**Name episodes by**, on the Settings tab, changes how they are named:

| Choice | Example |
| --- | --- |
| Date and time | `05-03-24-14-30.mp3` |
| Date and title | `2024-03-05 - Episode title.mp3` |
| Title | `Episode title.mp3` |

Whichever you choose, an episode whose name is already in use gets a number,
such as `Episode title (2).mp3`.

The app records which file holds each episode, so it knows what it has
downloaded whatever the files are called. Episodes already downloaded are
renamed to match your choice the next time you press **Download All**, if the
feed still lists them, and follow the title if the podcast changes it. Files
from before the record was kept are recognised by their names, including those
from early, unreleased versions, such as `2024-03-05.mp3`. A file you rename or
delete yourself is downloaded again.

Episodes already downloaded are skipped, so running it again downloads only
new episodes. Files are written as `.part` and renamed when finished, so a
stopped or failed download never looks complete. Stopping, with **Stop** or
Escape, deletes the `.part` files in the folders of the podcasts being
downloaded, so nothing unfinished is left behind; so does closing the app
mid-download. An episode whose server sends nothing for a minute, or sends a web
page instead, is given up on and counted as failed. If a server hangs up while
downloading is paused, the episode carries on from the same place once resumed,
or starts again if the server can't do that.

## Playing episodes

The Playback tab plays episodes you have downloaded. Choose a podcast and one of
its episodes, listed newest first, then press **Play**. **Pause** keeps your
place, and **Play** carries on from it; **Stop** goes back to the beginning.
**Back 10 seconds** and **Forward 30 seconds** move within the episode. It
carries on playing while you use the other tabs, until it ends or you close the
app.

It plays MP3, M4A (AAC), Ogg Vorbis, FLAC and WAV files. It can't play Opus or
WMA; open those in another app.

## Languages

The app is in English, German, Spanish and French. It starts in your computer's language if it
is one of those, and in English if not. **Language of the app**, on the
Settings tab, changes it straight away. Files are named the same way in every
language, so changing it never renames an episode.

## Keyboard shortcuts

"Ctrl" is Cmd (⌘) on macOS. Press F1 in the app to see this list.

| Keys | Action |
| --- | --- |
| Tab, Shift+Tab | Move between controls |
| Space, Enter | Press the control with the focus |
| Ctrl+1, Ctrl+2, Ctrl+3, Ctrl+4 | Go to General, Podcasts, Settings or Playback |
| Ctrl+O | Choose an OPML file |
| Ctrl+D | Download every episode |
| Ctrl+P | Pause or resume downloading |
| Escape | Stop downloading, after asking; close a dropdown list or the keyboard shortcuts |
| F1 | Show or hide the keyboard shortcuts |
| F2 | Say the status message again |
| Ctrl++, Ctrl+-, Ctrl+0 | Make everything larger or smaller, or reset it |

## Installing

Download the installer for your computer from the
[releases page](https://github.com/mediaswing/audioseek/releases/latest):

- **Ubuntu** (22.04 or later): `audioseek-<version>-ubuntu-amd64.deb` or `-arm64.deb`,
  installed with `sudo apt install ./audioseek-<version>-ubuntu-amd64.deb`.
- **Windows** (x64 or Arm): `audioseek-<version>-windows-x86_64.msi` or `-aarch64.msi`.
  It isn't code signed, so SmartScreen may ask you to confirm.
- **macOS** (11 or later, on Apple Silicon): `audioseek-<version>-macos-aarch64.pkg`.
  It isn't signed with a paid certificate, so macOS refuses to open it at first. Try
  to open it once, then go to **System Settings**, **Privacy & Security**, choose
  **Open Anyway** beside the message about it, and follow the installer's steps.
  There is no download for Intel Macs.

The app is called Podcast Downloader. Its program is `audioseek`.

## Updates

When it starts, the app asks GitHub for the latest release's version number,
and says if there is a newer one, with a link to download it. Nothing else is
sent, and it never downloads or installs anything itself. The check can be
turned off, or run by hand, in the Updates section of the Settings tab.

## Translating

Each language is one text file in `assets/languages`, in the
[Fluent](https://projectfluent.org/fluent/guide/) format, which any text editor
can change. To add a language:

1. Copy `en.ftl` to a file named for the language's code, such as `pl.ftl`,
   and translate what comes after each `=`. Keep the names before the `=`, and
   everything in `{ $braces }`. Notes in the file explain what those stand for.
2. Where a message has `[one]` and `*[other]`, give the forms your language
   has. Polish, for example, has `[one]`, `[few]` and `*[many]`.
3. In `src/i18n.rs`, add the language to `Language`, everywhere French is.
4. Run `cargo test`. It names any message that is missing or has a mistake in
   it, and any character the app's fonts can't show.

The fonts cover languages written in the Latin, Greek and Cyrillic alphabets.
Chinese, Japanese and Korean would need a font added in
`src/ui/appearance.rs`. Arabic and Hebrew can't be added yet, because egui,
which draws the window, doesn't lay out text from right to left.

The debug log's own notes, the command line and the details that the operating
system or network libraries add to an error are not translated. On Windows, the
buttons of dialog boxes are in the language of the computer.

## Building

    cargo build --release
    cargo test                  # Network-free tests
    cargo test -- --ignored     # Also fetches a real feed over the internet

The app builds its own installers from the release build:

    target/release/audioseek --package-macos dist   # macOS .pkg
    target/release/audioseek --package-deb dist     # Ubuntu .deb
    target/release/audioseek --package-msi dist     # Windows .msi (needs the WiX Toolset 6)

Pushing a tag such as `v1.0.0`, matching the version in `Cargo.toml`, runs
`.github/workflows/release.yml`, which builds, tests and scans the four
Ubuntu and Windows installers and publishes them as a GitHub release, with
notes from `CHANGELOG.md`. The macOS .pkg is made on a Mac with Apple Silicon by
`src/scripts/package-macos.sh`, with the tag checked out, which says how to add
it to the release. It is ad hoc signed, not notarised.

Settings are kept in `settings.json`, your podcasts and the record of which
file holds each episode in `podcasts.db` (an SQLite database), the debug log in `audioseek.log`, and the download record in
`output.log`, all in a `PodcastDownloader` folder in your application data
folder. Each run of Download All adds a line to the
download record counting what was downloaded and what failed, followed by a
line for each episode or feed that failed.

If `settings.json` is damaged, it is copied to `settings.damaged.json` before it is
replaced. Of web addresses, the debug log and the download record keep only the site,
as the rest can have a private key in it.

Podcast Downloader is under the MIT licence (`LICENSE`). The Ubuntu fonts are
under the Ubuntu Font Licence (`assets/fonts/UFL.txt`). The sounds are CC0
(`assets/sounds/CREDITS.txt`).
