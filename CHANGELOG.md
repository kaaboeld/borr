# Changelog

All notable changes to BORR are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions follow [Semantic Versioning](https://semver.org/).

The version source is [`VERSION`](VERSION). The same number is written to
`borr-desktop/Cargo.toml`.

## [Unreleased]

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
