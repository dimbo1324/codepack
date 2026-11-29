# Task Checklist

**Task:** Finish the paused post-2.2.0 work (`docs/__arch__/HANDOFF.md` §5) and resolve
every open question in `docs/__arch__/open-questions.md` as recommended, then widen test
coverage, verify the whole project, build the Windows installer for the owner's manual
test, and fast-forward `main` without pushing.

**Date:** 2026-11-29
**Branch:** `chore/finish-post-2.2-work`

Owner instructions, 2026-11-29: a lead (Claude Opus 5.5, effort high) and two senior-plus
subagents (Claude Sonnet 5.5, effort medium); a unified plan kept in an **untracked** file
and deleted at the end; all recommendations accepted; licence `MIT OR Apache-2.0`, holder
`dimbo1324`; all official development tools may be downloaded; merge into `main` with no
push; delete every branch except `main`, locally and on the remote; no release before the
owner's manual test.

## Preparation

- [+] Team configured: agent definitions pin model and effort; identities verified
- [+] Owner decisions recorded; unified plan written (untracked)
- [+] This checklist committed before the main work

## Implementation

- [ ] Q61 licence; Q22 rule budget and the rule-module updates
- [ ] Q62 suspended-process journal; Q63 protected processes and elevation; Q65; Q66
- [ ] Q17, Q43, Q30, Q31, Q20, Q67, Q2, Q64, Q24
- [ ] Q59, macOS packaging workflow, Q48 GPG signing; real-window E2E tests
- [ ] Documentation: README, overview, invariants, CHANGELOG, ROADMAP, consent text, notes
- [ ] Every open question moved to *Closed*; HANDOFF.md deleted

## Verification

- [ ] Coverage measured and widened, Rust and frontend
- [ ] Linux run of the process-control and touched crates (Docker)
- [ ] `cargo xtask gate` full and green
- [ ] Release build started; UI pass; `setup.exe` built for the owner

## Completion

- [ ] `main` fast-forwarded, not pushed
- [ ] Worktrees and every branch except `main` removed, locally and on the remote
- [ ] Plan file deleted
- [ ] Final report
