# Project rules

This is a private-use fork of [biomejs/biome](https://github.com/biomejs/biome). It carries a few commits on top of upstream's `main`: extra lint rules, and CI that works without upstream's paid runners.

Upstream's own instructions still apply to code: `CONTRIBUTING.md`, `AGENTS.md`, and the skills in `.agents/skills`.

## Where to work
- Edit in a git worktree on Windows. **Don't build or test on this machine: GitHub Actions does that.** A full build needs 40 to 75 GB. In WSL it grows the disk image on `X:`, which `df` inside WSL does not show, and it has already filled that drive and stopped WSL.
- Agents don't push. The orchestrator pushes the branch and starts the runs below; agents read the results with `gh run view`.
- A check is only evidence for the commit it ran on. Compare the run's `headSha` with the commit.

## Checks
All must pass. Start them on a branch, without releasing anything:

- `gh workflow run main.yml --ref <branch>` runs format, lint, dependency audit, tests on three systems, and doc tests.
- `gh workflow run release_from_main.yml --ref <branch>` builds the three release binaries. It publishes only from `main`.

The last two rows below are in neither run. Say so in the report if they matter to the change.

| Check | Command |
|---|---|
| Format | `cargo fmt --all -- --check` |
| Lint | `cargo lint` |
| Tests | `cargo nextest run --workspace --no-fail-fast` |
| Doc tests | `cargo test --workspace --doc --no-fail-fast` |
| Rule documentation | `cargo run -p rules_check` |
| Generated files are current | the generators below, then `git status` is clean |

Generators: `cargo run -p xtask_codegen -- analyzer`, then `--features configuration -- configuration`, `--features configuration -- migrate-eslint`, `--features schema -- schema`, and `--features schema -- bindings`.

A test that fails here and also fails on the upstream commit the branch is based on is upstream's. Name it in the report, with proof.

## Limits
- Never edit a generated file or a snapshot by hand. Regenerate it, and read the difference.
- Keep the difference from upstream small. Don't change upstream code that a fork commit does not need.
- A push to `main` publishes a GitHub release. Only the owner decides that.

## Secrets
None are in the repository. Releases use the token GitHub gives each workflow run.
