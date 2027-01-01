# Changelog

All notable changes to this project will be documented in this file.

## [0.2.1](https://github.com/Holzhaus/triseratops/compare/v0.2.0...v0.2.1) - 2027-01-01

### Dependencies

- *(deps)* update rust docker tag to v1.101

## [0.2.0](https://github.com/Holzhaus/triseratops/compare/v0.1.0...v0.2.0) - 2026-12-26

### Bug Fixes

- *(markers2)* Return error for invalid base64 data instead of panicking
- *(autotags)* Return error for incomplete version instead of panicking
- *(beatgrid)* [**breaking**] Support beatgrids without any markers
- *(beatgrid)* [**breaking**] Support beatgrids without a footer

### Dependencies

- *(deps)* update rust crate base64 to 0.23
- *(deps)* update rust crate id3 to v1.17.6
- *(deps)* [**breaking**] update rust crate nom to v8
- *(deps)* lock file maintenance ([#70](https://github.com/Holzhaus/triseratops/pull/70))
- *(deps)* update rust crate thiserror to v2.0.22 ([#71](https://github.com/Holzhaus/triseratops/pull/71))
- *(deps)* update rust crate thiserror to v2.0.23 ([#72](https://github.com/Holzhaus/triseratops/pull/72))
- *(deps)* update rust crate thiserror to v2.0.24 ([#73](https://github.com/Holzhaus/triseratops/pull/73))

### Refactor

- [**breaking**] Remove nom from the public API

### Testing

- *(beatgrid)* Add sample of a beatgrid without any markers
- *(beatgrid)* Add sample of a beatgrid without a footer

## [0.1.0](https://github.com/Holzhaus/triseratops/compare/v0.0.3...v0.1.0) - 2026-12-24

### License

- Relicense from AGPL 3.0 to MPL 2.0

### Dependencies

- Update `base64` to 0.22
- Update `thiserror` to 2

### Miscellaneous

- Update to Rust edition 2024, which requires Rust 1.85 or newer

## [0.0.3] - 2023-11-30

### Bug Fixes

- Also derive `Eq` for `Color` struct
- Remove needless borrow on `File::create()` argument
- Use variables directly in `format!` string
- Fix remaining clippy warnings
- Fix some clippy warnings

### Documentation

- Fix some phrasing issues in README.md

### Miscellaneous Tasks

- Update pre-commit hooks
- Fix false-positive in codespell hook
- Add markdownlint-cli2 hook
- Add prettier hook for YAML auto-formatting
- Add sourceheaders hook for automatic license headers
- Add `gitlint` hook
- Update pre-commit hooks
- Update dependencies to latest versions

### Styling

- Apply automatic changes from rustfmt
- Reformat YAML files in a consistent style
- Reformat Markdown files to fix various formatting issues
- Add source code headers to all source files

## [v0.0.2] - 2022-02-19

- Add initial support for reading the Serato Library #7
- Split MP4_ATOM string into mean and name parts #8
- Add methods to write tags to tag container #9
- Add native GEOB tag support to reader example #10
- Various code cleanups and improvements #13 #14 #15 #16

## [v0.0.1] - 2021-02-04

Initial release.
