# Contributing

## Commit Messages

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), e.g., `feat(library): Add support for smart crates`.
The changelog and the next version number are derived from them.

## Releases

[release-plz](https://release-plz.dev) keeps a pull request open with the next version and its changelog, based on the commit messages since the last release.
To release, review that pull request, edit `CHANGELOG.md` in it if needed, and merge it with a merge commit.
The version is then tagged, the crate is published to crates.io using [trusted publishing](https://crates.io/docs/trusted-publishing), and the GitHub release is created.

Do not edit `CHANGELOG.md` in other pull requests.
