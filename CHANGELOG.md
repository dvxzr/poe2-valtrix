# Changelog

All notable changes to Valtrix are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2]

### Added

- **Crafting**: the undo / redo shortcuts can be changed. Click a shortcut in the
  History card and press the new keys; right-click goes back to the default.

### Changed

- **Price Checker**: the listings appear as soon as the first search returns; the
  estimate follows once the wider searches are done. Those searches now wait a
  moment before going out, which keeps the request rate lower.

### Removed

- **Price Checker**: the "Example items" list. The page now shows only the session's
  check history.

### Fixed

- **Updates**: when GitHub's limit for anonymous API requests is reached, the update
  check falls back to the releases page instead of failing.

## [0.1.1]

### Fixed

- **Price Checker**: a few quick price checks in a row could trigger a 10-minute
  block from the trade site. Requests no longer go out in parallel bursts: one
  request at a time with a short random gap, and the wider search steps are skipped
  once there are enough close matches (usually 1 search + 2 fetches per check).

## [0.1.0]

First public release: a Windows desktop companion for Path of Exile 2 that stays within
GGG's third-party tool rules (no game memory, no packet inspection, no PoE login).

### Added

- **Dashboard**: overview of the other modules: the Divine ↔ Exalted rate and the
  week's biggest currency moves, recent price checks, the imported build, the Shop's
  week of trades and, when reading the game log is turned on, play statistics from
  `Client.txt` (play time per day by kind of area, maps run, deaths, level-ups, recent
  areas).
- **Price Checker**: hover an item in game and press **Alt+E** (configurable); an
  overlay shows an estimated price range, confidence, the similar listings it is based
  on and how the estimate was made. Anonymous, rate-limited searches on the official
  trade site (instant buyout); detailed or compact overlay layout.
- **Economy**: poe.ninja prices for the Currency Exchange categories, cached for
  15 minutes.
- **Build**: import a Path of Building (PoE 2) code or a pobb.in / pastebin link:
  class, level, equipment with mods, skills with supports and DPS, passives, defences.
  A **build library** keeps target builds and **compares** them with yours: overall
  match, prioritised next steps, gear slot by slot, skills gem by gem and the passives
  to take or refund on the tree.
- **Crafting**: offline crafting simulator (orbs, essences, omens, history and undo)
  and a modifier database by item level and tier; chances are equal-weight estimates.
- **Shop**: trade history read from `Client.txt` (opt-in): trade-site whispers matched
  with trade-window results, editable entries, totals at today's poe.ninja rate.
- Interface in 8 languages: English, Russian, Ukrainian, German, French, Spanish,
  Portuguese (Brazil) and Polish (Russian also switches item data and the trade site).
- 8 colour themes (neon and flat) with editable accent colours.
- Tray icon (close to tray, start minimized), single running instance, portable mode
  (`portable.flag` next to the exe).
- Updates from GitHub Releases: Settings → Updates checks at most once a day (can be
  turned off), shows the release notes and installs only on a click, with checksum
  verification and rollback.

[Unreleased]: https://github.com/dvxzr/poe2-valtrix/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/dvxzr/poe2-valtrix/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/dvxzr/poe2-valtrix/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/dvxzr/poe2-valtrix/releases/tag/v0.1.0
