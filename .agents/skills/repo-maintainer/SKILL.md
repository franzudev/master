---
name: repo-maintainer
description: Maintain the skill-tui repository (github.com/franzudev/skill-tui): triage issues, review pull requests, diagnose CI failures and prepare releases. Use when asked to triage, review, investigate a failing check, cut or verify a release, or keep CONTRIBUTING/README/templates accurate for this repo. Start from AGENTS.md and CONTRIBUTING.md; they are the source of rules.
---

# Maintainer workflow — skill-tui

Read first, every session:

1. `AGENTS.md` (if present) and `CONTRIBUTING.md` — rules, verification commands, triage
   policy, release process.
2. The configuration that matters: `.github/workflows/ci.yml`,
   `.github/workflows/release.yml`, `.github/CODEOWNERS`, `.github/dependabot.yml`, the
   issue and PR templates, `Cargo.toml`, `README.md`.
3. Live state, read-only: `git status`, `git log --oneline -10`, `git tag --sort=-v:refname`,
   `gh repo view`, `gh label list`, `gh issue list`, `gh pr list`, `gh run list`.
   If a command fails (no auth, no network), say so and continue with what is local.

Never push, merge, tag, publish or change GitHub settings unless the user asks for that
exact action. Drafts and local edits only.

## Output contract (all flows)

Every flow ends with:

- **Decision proposed** — one line (`answer+close`, `request info`, `approve with
  nits`, `request changes`, `fix in branch`, `release vX.Y.Z`).
- **Evidence** — commands run, output excerpts, file:line references.
- **Next step** — who does what, remote actions marked "needs approval".
- Drafts ready to paste: the comment text, or the exact diff/commands.
- Label/assignee suggestions use existing labels (`gh label list`) unless a new label is
  justified in the draft.

## Triage issue

1. `gh issue view <n> --comments`; read the template fields: version, environment, skill
   layout, steps, expected vs actual.
2. Duplicate search: `gh issue list --search "<keywords>" --state all`. Also check
   releases and `README.md` limitations.
3. Validate against the code: reproduce mentally from `src/*.rs` (state in `app.rs`,
   rendering in `ui.rs`, discovery in `skills.rs`, subprocess in `cli.rs`, strings in
   `i18n.rs`). Confirm whether the report matches a real code path; cite `file:line`.
4. Classify: `bug` (reproducible), `enhancement`, `question` (answer and close),
   `duplicate` (link original), `invalid`/`wontfix` (one sentence of reasoning),
   `good first issue` only for self-contained test-covered areas.
5. Missing data: ask once with the exact missing fields from the template; propose
   closing after 30 days of silence.
6. Security-flavored reports: stop public triage, point to `SECURITY.md` (private
   vulnerability reporting).
7. Draft: the comment, labels, assignee (default `@franzudev`), and a closing action
   only if the policy in CONTRIBUTING says so.

## Review pull request

1. `gh pr view <n> --json title,body,files,statusCheckRollup` and
   `gh pr diff <n>`; open the linked issue.
2. Checks: read `gh pr checks <n>` — do not review behavior while a required check is
   red without saying so.
3. Correctness: trace the changed code paths. Edge cases that matter here: missing or
   extra skill roots, symlinked skill directories, malformed frontmatter, unicode and
   whitespace in names, empty lists, terminal sizes 80×24, delete/copy targets, paths
   outside the roots, `npx` argument handling.
4. Regression: key bindings, column layout, filter defaults, i18n strings (Italian
   stays byte-identical), on-disk effects. Anything user-visible must update README.
5. Architecture: `app.rs` holds state and input, `ui.rs` renders, `skills.rs` discovers
   and parses, `cli.rs` streams subprocesses, `i18n.rs` owns strings. Flag duplicated
   logic that an existing helper already covers.
6. Tests: logic changes need tests; new UI states need a `TestBackend` assertion. A
   passing suite with no new coverage for new logic is a finding.
7. Every finding: `file:line`, impact, proposed fix. Mark blocking vs `nit:`.
8. Decision: approve, approve with nits, or request changes. Draft the review with
   `gh pr review --comment` phrasing (do not submit).

## Diagnose CI

1. `gh run list -L 10`; pick the failing run for the branch or PR.
2. `gh run view <id> --log-failed` — report the first meaningful error, not the last
   line. Include the failing command and the excerpt.
3. For PR runs from forks, check the workflow uses no secrets and has
   `permissions: contents: read`.
4. Reproduce locally with the same command in the same order as `ci.yml`
   (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --all-targets`, `cargo build --release --locked`).
5. Propose the smallest fix with evidence; if a test depends on host state (HOME
   contents, existing skill folders), propose synthetic fixtures via `App::demo`.
6. If a `gh-fix-ci` skill is installed, use it for the retrieval phase; otherwise the
   commands above are the whole loop.

## Prepare release

1. Baseline: `git tag --sort=-v:refname | head -1`; inspect
   `git log <last-tag>..main --oneline --no-merges`.
2. Version with SemVer from the commit types (`fix:` patch, `feat:` minor, breaking
   major — pre-1.0 may take a minor bump, state it). Propose `vX.Y.Z`.
3. Changelog draft: grouped by type, one line per user-visible change, breaking changes
   and migrations first, contributor credits.
4. Pre-flight: CI green on `main`; `cargo build --release --locked`; version in
   `Cargo.toml` matches the tag if it is bumped in-repo.
5. Release steps (needs explicit approval): annotated tag from a clean `main`, push the
   tag, watch `.github/workflows/release.yml` (`gh run watch`), verify every asset and
   `.sha256`, then edit the generated notes with the draft.
6. Verify the artifact: extract the Linux archive, run `./master` in a directory with
   skills, check the UI language line and one remote search.
7. If something fails after publishing, report it; do not delete or re-tag without the
   user's decision.

## Keep the docs true

When behavior changes, update in the same change: `README.md` (features, keys, roots,
configuration, limitations), `CONTRIBUTING.md` (commands, triage labels, ruleset values),
and this skill if a flow changes. Reuse the installed Superpowers skills for writing
(`writing-guidelines`, `docs-writing-standards`) instead of duplicating their rules here.
