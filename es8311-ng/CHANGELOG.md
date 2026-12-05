# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/sunsided/es8311/compare/v0.1.1...v0.1.2) - 2026-12-05

### Changed

- [**breaking**] The re-exported `registers` module follows `es8311-registers`, which now
  builds on `hardware-registers` 0.5 (see its changelog).
- `Config::new` derives `MCLK` with a saturating multiplication, so a sample rate above
  16.7 MHz no longer overflows.
- The constructors and builders of `Es8311` and `Config` are `#[must_use]`. The fallible
  methods document their errors.

## [0.1.1] - 2026-11-15

[0.1.1]: https://github.com/sunsided/es8311/releases/tag/v0.1.1

### Changed

- Dropped `#![deny(warnings)]`, so a warning added by a newer compiler can no longer
  fail the docs.rs build.

## [0.1.0] - 2026-11-15

[0.1.0]: https://github.com/sunsided/es8311/releases/tag/v0.1.0

### Added

- Blocking driver on `embedded-hal` 1.0 and async driver on `embedded-hal-async` 1.0
  (`async` feature): chip identification, reset and slave-mode clock configuration from
  `MCLK`, serial format and word length, DAC power-up and power-down, mute, volume with a
  configurable limit, and low-power standby.
- `init` leaves the DAC muted and the analog blocks powered down, and disables the
  loopbacks.
