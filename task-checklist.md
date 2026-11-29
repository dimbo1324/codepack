# Task Checklist

**Task:** Implement the module improvements proposed to the owner after release 2.2.0:
process control in module "System", single-file and history features in module "Pack",
three new modules (Disk, Environment, Autostart), macOS bundle, real-window E2E tests.

**Date:** 2026-11-29
**Branch:** `feat/modules-2.3`

Owner instruction, 2026-11-29: «приступай к реализации всего этого, что ты мне предложил».
Owner instruction, 2026-11-29, later the same task (publish authorisation): at the very
end merge everything into `main` and push; no new release; delete every local and remote
branch except `main`; clean the project of build output and other artifacts, as freshly
cloned; delete all binaries (the owner builds the Windows executables themselves).

Held back, needing the owner: auto-update (breaks invariant I1 and needs a signing key),
code signing (needs a purchased certificate; only secret-gated CI hooks here).

Owner instructions, 2026-11-29, later: pause after the running work and describe the state
in a file (`docs/__arch__/HANDOFF.md`); then merge everything into `main` even though the
work is unfinished, so that nothing is lost.

## Preparation

- [+] Orientation and cross-agent contracts
- [+] This checklist committed before the main work (`b01e6aa`)

## Implementation

- [+] System: process identity, CPU/disk rates, guarded actions, autostart, volumes
- [+] Pack: single-file plan/tree/split/selection/changed-only/clipboard, 7z and RAR reading,
      export comparison, CLI flags
- [+] New crates: disk usage, development environment (secrets masked)
- [+] UI: process control, port actions, Disk/Environment/Autostart modules, Pack features,
      per-project settings, consent v2
- [+] Desktop commands for all of the above; suspended processes resumed on normal exit
      (not on a crash or forced kill — see HANDOFF §7)
- [-] macOS bundle in release and secret-gated signing hooks done; real-window E2E workflow
      not started
- [-] Installer consent text and the broken parts of README updated; other documents, owner
      decisions and rule modules not updated

## Verification

- [+] Every agent branch reviewed before merging (security-critical parts read, not every line)
- [+] `cargo xtask gate` green, 11/11, 2026-11-29T12:55:02Z
- [-] Browser pass and release-build launch on the merged code not done

## Completion

- [+] Tracked binaries removed; the gate accepts a repository without an installer
- [-] Fast-forwarded into `main` (unfinished, on the owner's instruction); push and CI pending;
      no tag, no release
- [-] Local and remote branches other than `main` not deleted
- [-] Working copy not cleaned
- [+] Final report
