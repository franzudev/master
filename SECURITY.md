# Security policy

## Supported versions

The latest release is supported. Pre-1.0, only the newest tagged version receives fixes.

| Version | Supported |
| --- | --- |
| latest `vX.Y.Z` | yes |
| older tags | no |

## Reporting a vulnerability

Do not open a public issue.

1. Use GitHub's private vulnerability reporting on this repository:
   **Security → Report a vulnerability**
   (if the form is not available yet, the maintainer must enable it in
   *Settings → Code security → Private vulnerability reporting*).
2. Include: affected version or commit, OS, the skills layout in use, reproduction
   steps, impact, and any proof of concept.
3. You will get an acknowledgement within 7 days and a decision (accepted / needs more
   information / not a vulnerability) within 30 days.

Fixes for accepted reports are prepared in a private branch, released as a patch
version, and credited in the release notes unless you prefer otherwise.

## Scope

`master` reads skill folders, parses `SKILL.md` frontmatter, renders a TUI, and shells
out to `npx skills`. In scope: path handling outside the configured roots on
delete/copy, terminal escape injection through skill names or descriptions, command
injection through `npx` arguments, unsafe handling of symlinked skill directories.
Out of scope: vulnerabilities in the `skills` CLI itself (report upstream), in npm, or in
your terminal emulator.
