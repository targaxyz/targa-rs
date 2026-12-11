# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-11

### Added

- `wording` feature (on by default): `targa::wording`, the
  [targa-wording](https://github.com/targaxyz/targa-wording-rs) crate, and
  scam wording in `scan` (`Kind::Wording`).
- `payments` feature (on by default): `targa::payments`, the
  [targa-payments](https://github.com/targaxyz/targa-payments-rs) crate, and
  payment details in `scan` (`Kind::Contact`, `payment_*` labels). A
  contact that overlaps a payment detail is dropped; payment details are
  not checked as look-alikes.
- `ScanOptions::wording` and `ScanOptions::payments`, also passed to
  `scan_profile`.

### Changed

- `profile` is targa-profile 0.2.0: wording from targa-wording in ten
  categories, payment details, a revised risk rule.

## [0.1.1] - 2026-12-11

### Changed

- Examples, docs and tests use only fictional contacts: example domains,
  sample mailboxes, demo handles and fictional phone ranges. No change to the
  library.

## [0.1.0] - 2026-12-11

### Added

- First release: the Targa tools in one dependency, one feature per tool
  (`unmask`, `contacts`, `links`, `lookalike`, `profile` on by default;
  `qr` off, Rust 1.85.1), each re-exported as a module, and the
  `targa-finding` types at the top.
- `scan(text)` and `scan_with(text, &ScanOptions)`: disguised words, then
  contacts and links on the text and on its unmasked form (placed back on
  the original, `found_after_unmasking`, reported once), then look-alikes
  of a protected list; sorted by span.
- `ScanOptions`: one `AllowList` for every tool, a switch per tool, a
  minimum confidence, the protected list.
- `scan_profile(&Profile, &ScanOptions)`, over targa-profile.
- `serde` feature, passed through to every tool.

[Unreleased]: https://github.com/targaxyz/targa-rs/compare/targa-v0.1.1...HEAD
[0.1.1]: https://github.com/targaxyz/targa-rs/compare/targa-v0.1.0...targa-v0.1.1
[0.1.0]: https://github.com/targaxyz/targa-rs/releases/tag/targa-v0.1.0
