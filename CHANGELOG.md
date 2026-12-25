# Changelog

All notable changes to BORR are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions follow [Semantic Versioning](https://semver.org/).

The version source is [`VERSION`](VERSION). The same number is written to
`borr-desktop/Cargo.toml`.

## [Unreleased]

## [0.1.3] - 2026-12-25

### Added

- Meaning compression is on by default. Text comes back shorter and rewritten. Pictures come back re-encoded. The app asks before packing. Video stays original until you raise the slider. Audio stays unchanged.

### Changed

- The app makes a new random key for every archive and shows it once, after packing. The key is no longer typed as a password. Older archives still open with their passwords.
- `borr pack` without `--key` makes a new random key and prints it once. `--key` still sets your own key.
- The app saves to a folder that you choose, and never replaces an existing archive or folder.

### Fixed

- Copy and paste shortcuts work in the app.

- Warn before packing text and pictures with meaning compression
- Fix app
- Add the semantic text, picture, and video codecs
- Record degree-5 video metrics and the 4.0× compression ratio.
- Record the replacement-set metrics and the 9227641-byte video archive.
- Keep local planning notes out of the repository.

## [0.1.2] - 2026-12-20

### Changed

- The release ships two macOS downloads: the CLI binary `borr`, and the desktop app `BORR.app`.
- The CLI packs with `borr pack` and unpacks with `borr unpack`. The key is required.

- Ship one CLI binary and a macOS desktop app.
- Rewrite the README in English to match the documentation.

## [0.1.1] - 2026-12-20

### Changed

- The repository root describes BORR. The TamaTama game, experiments, and retired site illustrations live in `archive/`.
- Binary builds go through `scripts/build.sh`. Releases are built by `scripts/release.sh`.
- The site lives in a separate `borr-site` repository for Vercel.
- Locally, the archiver project and the site sit side by side under `Work/expo/borr`.

- Record the sibling site layout and English changelog
- Move the site into its own repository
- Initial BORR tree

## [0.1.0] - 2026-12-20

### Added

- `borr-pack` and `borr-unpack`. The key is required.
- Site: landing page, documentation, and local app.
- Favicon with the capybara head.
