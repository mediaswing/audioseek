# Changelog

All notable changes to Podcast Downloader are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.3.0] - 2026-12-12

### Added

- Download All now reads every feed first, then asks before downloading,
  saying how many episodes there are, how big they are, and how long they are
  likely to take at the connection's current speed.

### Changed

- When the downloads end, a box says how many episodes were downloaded and
  whether any failed, in place of a success or failure sound for each episode.
- Stopping the downloads, with Stop or Escape, deletes every unfinished `.part`
  file in the folders of the podcasts being downloaded, including any left
  from an earlier run. Closing the app mid-download does the same.
- Stop is acted on at once, even while a server is slow to answer or has
  stopped sending. An episode whose server sends nothing for a minute is
  given up on and reported as failed, rather than waited on for hours.

## [1.2.0] - 2026-12-09

### Added

- First release from this repository.
- Reads an OPML file of podcast feeds and downloads every episode of the
  podcasts you choose, into a folder for each podcast.
- Remembers your podcasts, and which are ticked, between runs. The Podcasts
  tab lists them, each with a link to remove it.
- Names each episode by its publication date and time, such as
  `05-03-24-14-30.mp3`, and skips episodes already downloaded.
- An accessible window: tabs, a status bar that screen readers announce, full
  keyboard control, sounds, and Standard and High Contrast appearances.
- Checks GitHub for a new version when it starts, which can be turned off on
  the Settings tab.
- Installers for macOS (Apple Silicon), Ubuntu (amd64 and arm64) and Windows
  (x64 and Arm).
