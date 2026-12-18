# Changelog

All notable changes to Podcast Downloader are recorded in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pushing a version tag publishes the matching section below as that release's
notes.

## [Unreleased]

## [1.5.0] - 2026-12-18

The first public release.

### Added

- Read an OPML file of podcast feeds and download every episode of every
  podcast in it, each podcast in its own folder.
- A Podcasts tab listing every podcast, each with a checkbox and a **Remove**
  link; podcasts and their ticks are remembered between runs.
- An estimate before downloading of how many episodes there are, how big they
  are, and how long they are likely to take.
- Episodes named by their publication date and time, with files from versions
  before 1.1.0 renamed so they aren't downloaded again.
- Pause, resume and stop, with unfinished `.part` files cleaned up.
- Full keyboard control, screen reader announcements, sounds, and Standard or
  High Contrast appearance.
- A check for newer releases on start, which can be turned off.
- Installers for macOS (Apple Silicon), Ubuntu (amd64 and arm64) and Windows
  (x64 and Arm).

[Unreleased]: https://github.com/mediaswing/audioseek/compare/v1.5.0...HEAD
[1.5.0]: https://github.com/mediaswing/audioseek/releases/tag/v1.5.0
