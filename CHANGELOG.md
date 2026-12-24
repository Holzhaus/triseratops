# Changelog

All notable changes to this project will be documented in this file.

## [0.0.4](https://github.com/Holzhaus/triseratops/compare/v0.0.3...v0.0.4) - 2026-12-24

### Bug Fixes

- fixup! ci(dependabot): Use dependabot for automatic updates

### Dependencies

- *(deps)* Bump actions/checkout from 2 to 4
- *(deps)* Bump actions/setup-python from 2 to 5
- *(deps)* Bump peaceiris/actions-gh-pages from 3 to 4
- *(deps)* Update thiserror requirement from 1 to 2
- *(deps)* Update `base64` to 0.22
- *(deps)* Add `Cargo.lock`
- *(deps)* Bump rust-lang/crates-io-auth-action from 1.0.1 to 1.0.2
- *(deps)* Bump actions/upload-artifact from 4 to 5
- *(deps)* Bump rust-toolchain from 1.90 to 1.91
- *(deps)* Bump rust-lang/crates-io-auth-action from 1.0.2 to 1.0.3
- *(deps)* Bump actions/checkout from 5 to 6
- *(deps)* pin dependencies ([#49](https://github.com/Holzhaus/triseratops/pull/49))
- *(deps)* update rust crate thiserror to v2.0.21 ([#50](https://github.com/Holzhaus/triseratops/pull/50))
- *(deps)* update rust crate textwrap to v0.16.4 ([#55](https://github.com/Holzhaus/triseratops/pull/55))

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
