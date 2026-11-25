# master — a terminal UI for agent skills

Browse every skill installed for your coding agents, see which agents can use it, and
install, update, copy or delete skills without leaving the terminal.

Built with [ratatui](https://ratatui.rs). Single static binary, no runtime dependencies.

![demo](assets/demo.png)

## Features

- **One list for every root** — scans the global skill folders of OpenCode, Claude Code,
  Codex and the `.agents` convention, plus the matching folders of the directory you run
  the command in.
- **Agent visibility** — reads the active preset of `oh-my-opencode-slim.json` and shows,
  per skill, which agents can see it (dot per agent, `n/N` in the table).
- **Duplicates surfaced** — the same skill installed in several roots is flagged, and
  delete warns about the other copies.
- **Search & install** — searches [skills.sh](https://skills.sh) through the `skills` CLI
  (`npx skills find`), installs with `npx skills add -g`, updates with
  `npx skills update`, streaming the output in a log pane.
- **Local maintenance** — delete (with confirmation), copy a skill to another root,
  edit `SKILL.md` in `$EDITOR`, filter by text or by origin.
- **Keyboard first** — vim-style navigation, no mouse required.

## Install

### Prebuilt binary (recommended)

Download the archive for your platform from
[Releases](https://github.com/franzudev/skill-tui/releases) and put `master` on your
`PATH`.

### From source

```sh
cargo install --git https://github.com/franzudev/skill-tui --locked
```

or, in a checkout:

```sh
cargo build --release
./target/release/master
```

## Usage

```sh
master
```

Two tabs: **Locali** (installed skills) and **Cerca** (search skills.sh).

| Key | Action |
| --- | --- |
| `↑` `↓` / `j` `k` | Move selection |
| `PageUp` `PageDown` | Move by a page |
| `/` | Focus the local filter (name or description) |
| `s` | Filter the list by origin (all / opencode / .agents / claude / codex / project roots) |
| `f` | Jump to the remote search tab |
| `d` | Delete the selected skill (confirmation, symlinks unlinked, dirs removed) |
| `c` | Copy the selected skill to another root (modal lists the targets) |
| `e` | Open the skill's `SKILL.md` in `$EDITOR` |
| `u` | Update the selected skill through the `skills` CLI |
| `i` | Install the selected search result |
| `o` | Open the selected result on skills.sh |
| `r` | Rescan the roots |
| `q` | Quit |

In the **Cerca** tab, type a query and press `Enter`; results show the package id and its
install count.

![Search on skills.sh](assets/search.png)

## Where skills come from

A skill is a directory containing a `SKILL.md` file. `master` scans, in order:

| Label | Path |
| --- | --- |
| `opencode` | `~/.config/opencode/skills` |
| `.agents` | `~/.agents/skills` |
| `claude` | `~/.claude/skills` |
| `codex` | `~/.codex/skills` |
| `proj/opencode` | `./.opencode/skills` |
| `proj/.agents` | `./.agents/skills` |
| `proj/claude` | `./.claude/skills` |
| `proj/codex` | `./.codex/skills` |

Project roots are relative to the directory you run the command in and only appear when
they exist. Missing directories are skipped silently.

The name and description come from the YAML frontmatter of `SKILL.md` (flat `key: value`
lines; the directory name is used when `name` is missing).

## Agent visibility

Visited agents are read from the active preset of
`~/.config/opencode/oh-my-opencode-slim.json`:

```json
{
  "preset": "default",
  "presets": {
    "default": {
      "orchestrator": { "skills": ["*"] },
      "reviewer": { "skills": ["sql-review", "!dangerous-one"] }
    }
  }
}
```

Each agent's `skills` list is matched against the skill name in order, gitignore-style:
`*` includes everything, `!name` excludes, the last matching pattern wins. An empty list
means no skills.

## Remote operations

Search, install and update are delegated to the public
[`skills` CLI](https://www.npmjs.com/package/skills) (the client of skills.sh), so
nothing about the registry is reimplemented here. Commands run with stdin closed and
`npm_config_registry=https://registry.npmjs.org/` so a project-level `.npmrc` cannot
redirect them to an internal registry.

## Configuration

| Variable | Meaning |
| --- | --- |
| `EDITOR` / `VISUAL` | Editor used by `e` (falls back to `vi`) |
| `HOME` | Base directory of the global roots |
| `LC_ALL` / `LC_MESSAGES` / `LANG` | UI language: Italian when the value starts with `it`, English otherwise |

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The test suite covers the scanners, frontmatter parsing, the `skills find` parser, agent
visibility and the UI states through `ratatui`'s `TestBackend`.

## Limitations

- The detail pane has no scrolling; very long descriptions are clipped on small
  terminals.
- Remote commands depend on the `skills` CLI being reachable through `npx`; network
  errors are shown in the log pane.
- Agent visibility understands `oh-my-opencode-slim` presets only.

## Contributing

Small, focused pull requests are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md) for setup, the verification commands and the review
criteria. Security reports go through [SECURITY.md](SECURITY.md), never a public issue.
Participation follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

MIT — see [LICENSE](LICENSE).
