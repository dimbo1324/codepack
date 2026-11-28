# Task Checklist

**Task:** Release 2.2.0 — fix the weekly CI failure, rewrite the desktop frontend as a
horizontal card workspace (React) with two monochrome themes, add module 2 (processes
and ports), RAR output, single-file project export (Markdown/TXT) with a Desktop default,
audit and split oversized files, make every document English, then release.

**Date:** 2026-11-28
**Branch:** `feat/release-2.2-overhaul`

Owner instruction, 2026-11-28 (paraphrased from Russian): fix CI; delete the current
frontend and rewrite it after the pattern of `my-face-pay-pos/web/console` (cards,
horizontal navigation, dark and light monochrome themes); more strict tests; code audit
(dedupe, dead code, races, magic values, files over 750 lines, redundant docs, all docs
English); module 2 with running processes and occupied ports, easy switching between
modules and a slight palette change per module; RAR support; single-file export of the
whole project as Markdown (default) or TXT with relative (default) or absolute paths and
the safety modes; save to the Desktop by default with a choice of location; then test,
build a new installer, merge into `main`, push and release. This is the explicit publish
authorisation.

## Preparation

- [ ] Orientation: git state, ROADMAP, overview, previous checklist, open questions
- [ ] Study the reference console (React, Tailwind, zustand, ring navigation)
- [ ] This checklist committed before the main work

## Implementation

- [ ] CI: `perf_smoke` — output directory dropped before the existence check
- [ ] Single-file export: Markdown/TXT, relative/absolute paths, safety modes, engine + CLI + desktop
- [ ] Default destination: the user's Desktop, still overridable
- [ ] RAR: writing through an installed RAR tool, detected and reported, honest when absent
- [ ] Module 2: processes and listening ports (new crate, desktop commands)
- [ ] Frontend rewritten in React + Tailwind + zustand: ring workspace, module switcher,
      dark/light monochrome themes, per-module palette shift
- [ ] Audit: non-test files over 750 lines split; magic values named; dead code removed
- [ ] Documentation: English only, redundant documents removed, current state described
- [ ] Rule modules updated for the new language policy; `AGENTS.md` regenerated

## Verification

- [ ] New unit tests: single-file export, RAR detection, system module, frontend logic
- [ ] `cargo xtask gate` green
- [ ] `perf_smoke` passes in release mode locally
- [ ] Desktop app launched and the new UI exercised

## Completion

- [ ] Version 2.2.0, installer rebuilt, `SETUP.txt` updated
- [ ] Fast-forward merge into `main`, push, tag `v2.2.0`
- [ ] Final report
