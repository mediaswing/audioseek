# Changelog

All notable changes to Podcast Downloader are recorded in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pushing a version tag publishes the matching section below as that release's
notes.

## [Unreleased]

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
