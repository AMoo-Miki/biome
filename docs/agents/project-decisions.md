# Project decisions

What the owner has settled, newest first.

## 2026-12-24
- **A release needs the Windows, Linux and Apple silicon Mac binaries.** The owner's Mac has an Apple M-series chip. The Intel Mac binary (`darwin-x64`) is optional: nobody uses it, so its build must not hold up a release.
- **Builds and tests run in GitHub Actions, not on the owner's machine.** Local builds filled a drive and took WSL down.
- **Update from upstream by rebasing.** The fork's commits sit on top of upstream's `main`, with no merge commits.

## 2026-09-04
- **CI is the core checks only, on GitHub's standard runners.** Upstream's `depot-*` runners need an account this fork does not have, so their jobs never start. Only `main.yml`, `pull_request.yml`, `actions_linter.yml` and `release_from_main.yml` are kept. Every other inherited workflow is deleted, including new ones upstream adds.
- **Releases are binaries on GitHub**, built by `release_from_main.yml`, for the owner's own Windows, macOS and Linux projects.
