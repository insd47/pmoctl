# Contributing

`main` is protected; every change lands through a pull request.

## Pull requests

- Open a pull request against `main`. It merges once the `check` and `title` checks pass and the branch is up to date
  with `main`.
- Pull requests are squash-merged. Keep the suggested commit title when merging (`<PR title> (#N)`); it becomes the
  commit on `main` and the changelog line.
- Commits inside a branch are free-form. Only the pull request title is kept.

## Pull request titles

Titles follow [Conventional Commits](https://www.conventionalcommits.org/) with an English subject:
`type: subject` or `type(scope): subject`. The `title` check enforces the format.

The type decides where the change appears in the changelog and whether it starts a release:

| Type                            | Changelog | Starts a release |
|---------------------------------|-----------|------------------|
| any type with `!` (`feat!:`)    | Changed   | yes              |
| `feat`                          | Added     | yes              |
| `fix`                           | Fixed     | yes              |
| `perf`, `revert`                | Changed   | yes              |
| `docs`, `refactor`, `test`, ... | omitted   | no               |

Mark a breaking change with `!`. For pmoctl that is any change to a command, an argument, a key name, or the output
format, since scripts depend on all of them.

## Releases

Releases are automated with [release-plz](https://release-plz.dev).

1. When a release-starting pull request merges, release-plz opens or updates a release pull request
   (`chore: release vX.Y.Z`) that bumps the version and adds a section to `CHANGELOG.md`.
2. Before merging it, edit that changelog section if users need more than the generated lines. Edit right before
   merging, because release-plz rewrites the pull request whenever `main` changes.
3. Merging the release pull request publishes `pmoctl` to crates.io, tags `vX.Y.Z`, and creates a GitHub release from
   the changelog section.

Never bump versions or edit released changelog sections by hand. The release pull request is opened with the
`RELEASE_PLZ_TOKEN` secret, a fine-grained personal access token limited to this repository (Contents and Pull
requests: read and write). Renew it before it expires; an expired token makes the release pull request job fail.

## Local checks

The `check` workflow runs on Linux, macOS and Windows:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Tests never touch a keyboard. Before opening a pull request that changes what is sent to the keyboard, run the affected
commands against a real one and say which model and firmware you used.

## Style

- README, documentation, comments, messages, workflow text, and pull request titles are written in English.
- `docs/protocol.md` records what is known about the protocol and how each fact was verified. Update it with any new
  finding.
