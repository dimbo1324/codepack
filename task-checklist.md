# Task Checklist

**Task:** Publish the post-2.2.0 work: fix the CI failure on macOS, push `main`, release
2.3.0 after a full local run and a green CI, delete every branch except `main`, remove the
files, folders and installed programs the owner listed, return the repository to the state
of a fresh clone, and remove every other trace of the project from this computer.

**Dates:** 2026-11-30
**Branch:** `chore/release-2.3.0`

Owner instructions, 2026-11-30: push to the remote; delete every branch except `main`,
locally and on the remote; delete the listed Desktop items and programs; prepare a new
release after a full run of the project, GitHub CI included; clean the repository to the
state of a fresh clone; remove every project artifact elsewhere on the computer.

## Preparation

- [ ] Project state, previous session transcript and branch list studied
- [ ] This checklist committed before the work lands

## Implementation

- [ ] macOS CI hang: cause addressed, time limit on the gate job
- [ ] Version 2.3.0: manifests, lock file, README, CHANGELOG, overview, ROADMAP

## Verification

- [ ] `cargo xtask gate` full and green
- [ ] Installer builds on Windows
- [ ] CI on GitHub green: gate on three systems, packaging, E2E

## Completion

- [ ] `main` pushed
- [ ] Release 2.3.0 tagged and published by `release.yml`, assets checked
- [ ] Branches other than `main` deleted
- [ ] Listed files, folders and programs removed
- [ ] Repository returned to the state of a fresh clone
- [ ] Project artifacts elsewhere on the computer removed
- [ ] Final report
