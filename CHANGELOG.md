# Changelog

All notable changes to Podcast Downloader are recorded in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pushing a version tag publishes the matching section below as that release's
notes.

## [Unreleased]

## [1.1.0] - 2026-12-25

### Added

- A choice on the Settings tab of how episodes' files are named: by date and
  time, as before, by date and title, or by title. Episodes already downloaded
  are renamed to match at the next download.

### Changed

- The app now records which file holds each episode, in `podcasts.db`, rather
  than going by file names alone. Version 1.0.0 can't open the database once
  this version has.

## [1.0.0] - 2026-12-25

The first public release.

### Added

- Read an OPML file of podcast feeds and download every episode of every
  podcast in it, each podcast in its own folder.
- A Podcasts tab listing every podcast, each with a checkbox and a **Remove**
  link; podcasts and their ticks are remembered between runs.
- An estimate before downloading of how many episodes there are, how big they
  are, and how long they are likely to take.
- Episodes named by their publication date and time, with files from early,
  unreleased versions renamed so they aren't downloaded again.
- Pause, resume and stop, with unfinished `.part` files cleaned up.
- Full keyboard control, screen reader announcements, sounds, and Standard or
  High Contrast appearance.
- A check for newer releases on start, which can be turned off.
- Installers for Ubuntu (amd64 and arm64) and Windows (x64 and Arm).

[Unreleased]: https://github.com/mediaswing/audioseek/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/mediaswing/audioseek/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/mediaswing/audioseek/releases/tag/v1.0.0
