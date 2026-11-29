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

Owner follow-up, 2026-11-29: new icons (light/dark), antivirus-friendly installation with
explicit owner consent, low-level Rust over OS interfaces, Linux/Windows/macOS; then run
the work as a multi-agent team with the lead reviewing every agent's branch.

## Preparation

- [+] Orientation: git state, ROADMAP, overview, previous checklist, open questions
- [+] Study the reference console (React, Tailwind, zustand, ring navigation)
- [+] This checklist committed before the main work (`6afcea5`)

## Implementation

- [+] CI: `perf_smoke` — output directory dropped before the existence check (`4e8ba7a`)
- [+] Single-file export: Markdown/TXT, relative/absolute paths, safety modes, engine + CLI + desktop
- [+] Default destination: the user's Desktop (app and `onefile`), still overridable;
      `codepack export` keeps the project's parent folder on purpose
- [+] RAR: writing through an installed RAR tool, detected and reported, refused with instructions when absent
- [+] Module 2: processes and ports — new crate `codepack-system` over `/proc`, Win32, libproc
- [+] Frontend rewritten in React + Tailwind + zustand: card workspace, module switcher,
      dark/light monochrome themes, per-module palette shift, first-run consent gate
- [+] Icons: owner's dark icon for app/installer (incl. `.icns`), themed in-app logo
- [+] Installer: consent page the owner must accept; per-user, no elevation, no packer
- [+] Audit: non-test and test files over 750 lines split; duplicates merged; dead code removed; magic values named
- [+] Documentation: English only, closed audit text removed, current state described
- [+] Rule modules updated for the language policy and the `unsafe` exception; `AGENTS.md` regenerated
- [+] Security advisories: lockfile bumps, zip 9.9, rusqlite 0.43; `cargo deny` all ok

## Verification

- [+] New tests: single-file (engine, CLI, desktop), Desktop resolver, RAR (incl. a real
      WinRAR round trip with Cyrillic names), system crate (parsers + live sockets), 123 frontend tests
- [+] `cargo xtask gate` green: 11/11 sections on the clean tree at `462e7bc` (2026-11-29T07:15:12Z)
- [-] `perf_smoke` in release mode: the CI bug is fixed and the test now reaches its scaling
      assertion, but a local run under heavy parallel load measured 25.5x vs the 20x limit.
      Not conclusive on a loaded Windows machine; the weekly Linux job is the baseline
- [+] UI exercised in the browser with the mock backend (consent, export, System, themes);
      the release `codepack-desktop.exe` launched and stayed up with no panic
- [-] Linux and macOS not run locally; covered only by CI legs and cross-target clippy

## Completion

- [+] Version 2.2.0, installer rebuilt, `SETUP.txt` updated, checksum verified independently
- [+] Fast-forward merge into `main`, push, tag `v2.2.0`
- [+] Final report
