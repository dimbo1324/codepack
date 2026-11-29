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

## Preparation

- [ ] Orientation and cross-agent contracts
- [ ] This checklist committed before the main work

## Implementation

- [ ] System: process identity, CPU/disk rates, guarded actions, autostart, volumes
- [ ] Pack: single-file plan/tree/split/selection/changed-only/clipboard, 7z and RAR reading,
      export comparison, CLI flags
- [ ] New crates: disk usage, development environment (secrets masked)
- [ ] UI: process control, port actions, Disk/Environment/Autostart modules, Pack features,
      per-project settings, consent v2
- [ ] Desktop commands for all of the above; suspended processes resumed on exit
- [ ] macOS bundle in release, real-window E2E workflow, secret-gated signing hooks
- [ ] Consent texts, owner decisions, documents, rule modules

## Verification

- [ ] Every agent branch reviewed before merging
- [ ] `cargo xtask gate` green
- [ ] UI exercised in the browser; release build launched; process actions checked on a
      throwaway process

## Completion

- [ ] Tracked binaries removed; the gate accepts a repository without an installer
- [ ] Fast-forward merge into `main`, push, CI green; no tag, no release
- [ ] Local and remote branches other than `main` deleted
- [ ] Working copy cleaned to a fresh-clone state
- [ ] Final report
