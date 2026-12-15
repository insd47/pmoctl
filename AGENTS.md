# Agent Instructions

Read these before changing anything:

- [README.md](README.md): what pmoctl is and how its commands are used.
- [CONTRIBUTING.md](CONTRIBUTING.md): pull requests, title types, releases, and local checks.
- [docs/protocol.md](docs/protocol.md): the keyboard protocol and how each part was verified.

On top of those:

- Work on a branch and open a pull request; never push to `main`, merge, or publish. The owner merges.
- Never bump versions or write released changelog sections. release-plz does both in its release pull request.
- Commit messages inside a branch are Korean, `type: 제목` with a noun-form subject. Pull request titles are English,
  because they become the commit on `main` and the changelog line.
- Never send the factory reset (`0x31`), firmware update, or any command `docs/protocol.md` does not describe to a
  real keyboard.
