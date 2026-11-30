# Task Checklist

**Task:** Finish the paused post-2.2.0 work (`docs/__arch__/HANDOFF.md` §5) and resolve
every open question in `docs/__arch__/open-questions.md` as recommended, then widen test
coverage, verify the whole project, build the Windows installer for the owner's manual
test; after it, fix everything the owner reported, test, document, review, and
fast-forward `main` without pushing.

**Dates:** 2026-11-29 to 2026-11-30
**Branch:** `chore/finish-post-2.2-work`

Owner instructions, 2026-11-29/30: a lead (Claude Opus 5.5, effort high) and senior-plus
subagents (Claude Sonnet 5.5, effort medium) — two, then up to five; a unified plan kept
in an **untracked** file and deleted at the end; all recommendations accepted; licence
`MIT OR Apache-2.0`, holder `dimbo1324`; rename to `homedeck`; all official development
tools may be downloaded; stop the agents and build the installer once business logic and
interface are done, for a manual test; then fix every reported defect
(`Desktop\косяки homedeck`), test, document, review with fixes; merge into `main` with no
push; delete every branch except `main`, locally and on the remote, losing nothing; no
release.

## Preparation

- [+] Team configured: agent definitions pin model and effort; identities verified
- [+] Owner decisions recorded; unified plan written (untracked)
- [+] This checklist committed before the main work

## Implementation

- [+] Q61 licence; Q22 rule budget and the rule-module updates
- [+] Q62 suspended-process journal; Q63 protected processes and elevation; Q65; Q66
- [+] Q17, Q43, Q30, Q31, Q20, Q67, Q2, Q64, Q24
- [+] Q59, macOS packaging workflow, Q48 GPG signing; real-window E2E tests
- [+] Rename to `homedeck` with data, project-file, environment and keyring migration
- [+] Manual-test fixes: tray, installer replaces the old version (and old codepack),
      `\\?\` paths, autostart switching, system inventory (crate, CLI, module), open the
      folder after saving, help hints and the Guide, decluttered screens, no English in
      the Russian interface, dark logo only, legacy archive out of the tree, consent v3
- [+] Documentation: README (with screenshots), overview, invariants, CHANGELOG, ROADMAP,
      consent texts, rule modules
- [+] Every open question moved to *Closed* (none left); HANDOFF.md deleted

## Verification

- [+] Coverage measured and widened in every Rust crate; frontend suite grown to 321 tests
- [+] Two rounds of code review with fixes (a link lost in migration, a redaction leak
      introduced and closed, credentials in inventory backups, git trusting foreign
      repositories, garbled Cyrillic, Wi-Fi export collisions, long working directories)
- [+] Linux: clippy for the whole workspace and process-control tests in Docker
- [+] `cargo xtask gate` full and green, 11/11 (2026-11-30T11:15:47Z, `b1e8306`)
- [+] Installer built: `homedeck_2.2.0_x64-setup.exe`, sha256 `1f07f5c9…04dd4a`
- [-] CI on GitHub (Linux, macOS, E2E, release signing) not run — nothing is pushed, by
      instruction; proven only after the owner pushes

## Completion

- [+] `main` fast-forwarded, not pushed
- [+] Worktrees and every branch except `main` removed (the remote already held only
      `main`); every branch kept first in a verified bundle outside the repository
- [+] Plan file deleted
- [+] Final report
