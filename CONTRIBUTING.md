# Contributing

Thanks for taking the time to improve `master`. This project is small on purpose: a single
Rust crate, one binary, no runtime dependencies. Keep changes in that spirit.

## Setup

Requirements:

- Rust 1.85+ (edition 2024). Install with [rustup](https://rustup.rs).
- A terminal with a truecolor-capable font for manual UI checks.

```sh
git clone https://github.com/franzudev/skill-tui.git
cd skill-tui
cargo build
./target/debug/master        # run from a project or from $HOME
```

The UI reads these folders, so running from a directory with `.agents/skills` or your
`~/.config/opencode/skills` shows real data.

## Verification

Run all of these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release --locked
```

CI runs the same commands on every push and pull request (job `check` in
`.github/workflows/ci.yml`). A pull request is not ready while any of them is red.

Manual check for UI changes: run `master` at 80×24 and at a wide size, and confirm the
footer hints, modals and filters still render without clipping.

## Issues → pull requests

1. **Open an issue for anything non-trivial** (new feature, behavior change). Small fixes
   (typos, docs, a broken parser edge case) can go straight to a pull request.
2. Use the issue templates. A bug report must include the `master --version` output
   (or commit hash), OS, terminal, the skill layout in use (which roots exist), steps to
   reproduce, and the expected versus actual behavior.
3. A pull request must:
   - explain the motivation and link the issue (`Closes #123`);
   - keep the diff focused — one concern per pull request;
   - list the verification commands run and their result;
   - state the user impact and any behavior change;
   - update `README.md` when user-visible behavior changes;
   - add or update tests for logic changes (scanners, parsers, filters, modals).
4. Keep the project conventions: Conventional Commits (`feat:`, `fix:`, `docs:`,
   `test:`, `refactor:`, `chore:`), `cargo fmt`, no new dependencies without a reason in
   the pull request description.

## Review criteria

Reviewers check, in this order:

- **Correctness**: does the change do what the issue asks, including edge cases
  (missing roots, malformed frontmatter, symlinked skill directories, unicode names)?
- **Regressions**: does it preserve existing behavior? Anything that changes a key
  binding, a column, a filter default or an on-disk write must say so.
- **Architecture**: one clear responsibility per module (`app.rs` state and input,
  `ui.rs` rendering, `skills.rs` discovery/parsing, `cli.rs` subprocess streaming,
  `i18n.rs` strings). Reuse the existing helpers instead of duplicating logic.
- **Tests**: logic changes come with tests; UI changes at least keep the `TestBackend`
  tests green and add a state test when a new state exists.
- **Docs**: README and this file stay accurate.

Every review comment states the file and line, the impact, and a proposed fix. Blocking
issues are separated from suggestions (`nit:`).

## Triage

Use only the labels that already exist unless a new one is agreed in an issue:

| Label | When |
| --- | --- |
| `bug` | Confirmed defect with a reproduction |
| `enhancement` | New capability or behavior change |
| `documentation` | Docs-only change |
| `question` | Usage question; answer and close |
| `good first issue` | Self-contained, test-covered area, no design decisions |
| `help wanted` | Maintainer will not get to it soon |
| `duplicate` | Same as an earlier issue; link the original |
| `invalid` | Not reproducible or out of scope; explain why |
| `wontfix` | Deliberate non-goal; explain the reason |
| `accessibility` | Barrier affecting users of assistive technology |

Rules:

- **Duplicates**: link the original, close the new one only after the reporter confirms.
- **Missing information**: ask once, with the exact fields needed (version, OS, terminal,
  roots layout, reproduction). Close after 30 days of silence.
- **Out of scope**: close as `invalid` or `wontfix` with one sentence of reasoning and a
  pointer to what would be accepted instead.
- **Security reports**: never triage in public. Point the reporter to `SECURITY.md`.
- Propose `needs-info` and `ci` labels only if triage volume justifies them; add them in
  the repository settings first, then reference them here.

## Security

Do not open a public issue for a vulnerability. Follow [`SECURITY.md`](SECURITY.md).

## Releases

Releases are tag-driven and manual; there is no release pull request.

Direct pushes to `main` are blocked by the ruleset: every change, including a release
bump, lands through a pull request.

1. Choose the version with SemVer: `fix:` → patch, `feat:` → minor, breaking change →
   major (while pre-1.0, a breaking change may be a minor bump — say so in the notes).
2. Bump `version` in `Cargo.toml` on a branch, refresh `Cargo.lock` (`cargo check`),
   open a pull request titled `chore: release vX.Y.Z` and merge it (squash).
3. From the merged `main`, tag the squash commit and push the tag:

   ```sh
   git pull --ff-only
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

4. `.github/workflows/release.yml` builds Linux x86_64/aarch64, macOS arm64 and Windows
   x86_64, uploads the archives (plus `.sha256` on Unix) and generates the release notes
   from commits since the previous tag.
5. Verify the release: every asset present, checksums match the archives, the binary in
   the Linux archive runs (`./master` from a checkout with skills present).
6. Edit the generated notes: add a short summary, list breaking changes and migrations,
   and credit external contributors.

Release Please is deliberately not used: with one maintainer and conventional commits,
a tag plus generated notes is less machinery, and the release workflow already derives
the changelog.

## Repository settings (maintainer, GitHub UI)

These are not enforced by the repository files; apply them in the GitHub settings:

- **Ruleset** on `main`:
  - require a pull request before merging (0 required approvals — single maintainer;
    raise it when there is a second regular reviewer);
  - require status check `CI / check` (the `check` job of `ci.yml`);
  - block force pushes; require linear history; allow squash merge only.
- **Merge settings**: disable merge commits and rebase merges, enable *delete branch on
  merge*, enable *auto-merge* (squash).
- **Security**: enable *private vulnerability reporting* (this is the channel used by
  `SECURITY.md`), enable Dependabot alerts, secret scanning and push protection.
- **Labels**: the defaults are enough; add `needs-info` / `ci` only when triage volume
  makes them useful.
