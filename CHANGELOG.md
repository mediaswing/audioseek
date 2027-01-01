# Changelog

All notable changes to Podcast Downloader are recorded in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pushing a version tag publishes the matching section below as that release's
notes.

## [Unreleased]

## [1.3.8] - 2027-01-01

### Added

- Choose which episodes of a podcast to download. Right-click a podcast's name, or use
  its new **Options** link on the Podcasts tab, to list its episodes and tick the ones
  you want.
- Give a podcast a date, in the same place, and **Download All** leaves out its episodes
  published before then.

### Changed

- The list of podcasts is kept in a new format. Version 1.3.2 and earlier can't open it
  once this version has.

### Fixed

- Settings that can't be read are copied to `settings.damaged.json` before they are
  replaced, and the status bar says so.
- An episode's title is no longer taken from an image, or another feed, named inside
  it.
- A finished download that can't be given its name no longer leaves a `.part` file
  behind.

### Security

- The debug log and the download record no longer hold the whole addresses of feeds
  and episodes, which for paid podcasts can have a private key in them. Only the site
  is kept.

## [1.3.2] - 2027-01-01

### Added

- A download for Macs with Apple Silicon, running macOS 11 or later.

### Fixed

- Episodes are no longer all downloaded again when a podcast's feed starts giving
  its dates in another time zone, as can happen when it moves to another host.
- A feed or OPML file with an `&` that should have been written `&amp;` no longer
  fails to open, or loses the podcasts or episodes that have one.
- Feeds and OPML files that aren't in UTF-8 no longer lose their accented letters.
- A web page sent in place of an episode, such as a Wi-Fi login page, is counted
  as a failure rather than saved as the episode.
- An episode no longer fails because its server hung up while downloading was
  paused.
- The Ubuntu package installs `zenity`, which shows the app's questions. Without
  it, downloading never started.

### Security

- A feed can no longer choose any ending for an episode's file, such as `.exe`.
  Only those of audio, video and documents are used.
- Updated the `zbus` library, used on Ubuntu, to fix RUSTSEC-2026-0752.

## [1.3.0] - 2026-12-31

### Added

- The app can be in German, Spanish or French as well as English. It follows the
  computer's language unless one is chosen on the Settings tab. The README says
  how to add another.

### Fixed

- **Check for updates now**, on the Settings tab, no longer runs off the edge of
  a narrow window.

## [1.2.0] - 2026-12-31

### Added

- A Playback tab, below Settings, that plays downloaded episodes, with buttons
  to play, pause, stop, and move back 10 or forward 30 seconds. Ctrl+4 goes to it.

### Security

- Updated the `zbus` and `zvariant` libraries, used on Ubuntu, to fix
  RUSTSEC-2026-0724, RUSTSEC-2026-0740 and RUSTSEC-2026-0741.
