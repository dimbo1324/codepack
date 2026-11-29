# Task Checklist

**Task:** Revise `docs/__arch__/open-questions.md` against the code: close what is already
answered, record the owner decisions of 2026-11-29, and give every still-open question a
recommendation and an implementation sketch, so the open list can be emptied before a
long pause in development.

**Date:** 2026-11-29
**Branch:** `main` (owner instruction for this task: work directly in `main` and finish with
a quick push, without running the gate first).

The previous task (module improvements after 2.2.0) is paused, not finished; everything it
left is listed in `docs/__arch__/HANDOFF.md` §5–§7.

## Preparation

- [+] Orientation: git history, ROADMAP, overview, HANDOFF, open questions
- [+] This checklist committed before the main work

## Implementation

- [+] Every open question checked against the code, not against older documents
- [+] Questions already answered in the code closed, with the commit that answered them
- [+] Owner decisions of 2026-11-29 recorded (process control, five modules, readable
      7z/RAR bundles, no binaries in the repository, auto-update held)
- [+] New questions raised by the paused task recorded with stable IDs
- [+] Every open question carries a recommendation, an implementation sketch and a
      rough effort
- [+] HANDOFF updated where this task finished one of its items
- [+] Owner decision recorded on request: random bytes only from the OS generator, no
      hardware TRNG, encrypted bundles not planned

## Verification

- [+] Self-review of the diff: documentation only, English, no secrets
- [-] Two stale "Known debt" lines in `docs/architecture/overview.md` (MCP ignores
      cancellation; 7z/RAR cannot be reopened) found but not fixed — out of this task's
      scope, added to `HANDOFF.md` §5 item 3

## Completion

- [+] Committed on `main` and pushed (quick push, gate not run — owner instruction;
      the push is the last step, so this mark is written just before it)
- [+] Final report
