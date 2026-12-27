# Changelog

All notable changes to BORR are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions follow [Semantic Versioning](https://semver.org/).

The version source is [`VERSION`](VERSION). The same number is written to
`borr-desktop/Cargo.toml`.

## [Unreleased]

### Changed

- The README compares BORR with 7-zip and ZIP, and states the size win and the key requirement.

## [0.1.4] - 2026-12-27

### Changed

- Exact mode is the default. Packing keeps the original bytes unless Meaning is turned on.
- The command line, errors, and `unpack.log` are in English. Internal pack timers are no longer printed.
- The app labels Meaning instead of Progressive, and asks before a lossy pack.

### Added

- The app has an icon and an About window.
- The site publishes SHA-256 sums for the downloads.

### Removed

- The leftover `borr-pack`, `borr-unpack`, and `borr-crystal` programs. Packing and unpacking stay in `borr`.
- Internal pack timers and the per-file codec report. A pack prints the archive, its size, and the seal.

## [0.1.3] - 2026-12-25

### Added

- Meaning compression is on by default. Text comes back shorter and rewritten. Pictures come back re-encoded. The app asks before packing. Video stays original until you raise the slider. Audio stays unchanged.

### Changed

- The app makes a new random key for every archive and shows it once, after packing. The key is no longer typed as a password. Older archives still open with their passwords.
- `borr pack` without `--key` makes a new random key and prints it once. `--key` still sets your own key.
- The app saves to a folder that you choose, and never replaces an existing archive or folder.

### Fixed

- Copy and paste shortcuts work in the app.

## [0.1.2] - 2026-12-20

### Changed

- The release ships two macOS downloads: the CLI binary `borr`, and the desktop app `BORR.app`.
- The CLI packs with `borr pack` and unpacks with `borr unpack`. The key is required.
- The README is in English and matches the documentation.

## [0.1.1] - 2026-12-20

### Changed

- The repository root describes BORR. The TamaTama game, experiments, and retired site illustrations live in `archive/`.
- Binary builds go through `scripts/build.sh`. Releases are built by `scripts/release.sh`.
- The site lives in a separate `borr-site` repository for Vercel.
- Locally, the archiver project and the site sit side by side under `Work/expo/borr`.

## [0.1.0] - 2026-12-20

### Added

- `borr-pack` and `borr-unpack`. The key is required.
- Site: landing page, documentation, and local app.
- Favicon with the capybara head.
