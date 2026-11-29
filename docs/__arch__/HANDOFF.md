# Handoff: module improvements after 2.2.0 (paused)

**Written:** 2026-11-29 (UTC-03:00). Temporary working document: delete it once the work
below is finished and recorded in `ROADMAP.md`, `CHANGELOG.md` and `open-questions.md`.

## 1. Where things stand

| | |
|---|---|
| Branch holding the work | `main` — `feat/modules-2.3` was fast-forwarded into it on the owner's instruction, although the task is unfinished |
| Pushed | yes — `origin/main` was at `37d2baa` on 2026-11-29T10:01:08-03:00 |
| Version | still 2.2.0; no version bump, no tag, no release |
| Gate | `cargo xtask gate` 11/11 green on Windows, 2026-11-29T12:55:02Z |
| Task checklist | replaced by the open-questions revision on 2026-11-29; §5 below is the remaining work |

Owner instructions, 2026-11-29: first pause after the running work and describe what is
done and what remains; then merge everything into `main` even though the work is
unfinished, so that nothing is lost.

## 2. Standing owner instructions for the end of this task

Step 1 is partly done (merged into `main`; push as noted above). The rest is not executed:

1. Merge everything into `main` and push to the remote.
2. **No new release** (no tag).
3. Delete every local and remote branch except `main`.
4. Clean the project of build output and other artifacts, so the folder looks freshly
   cloned from GitHub.
5. Delete all binaries (executables); the owner builds the Windows program themselves.

Notes for step 3–4:

- The only extra remote branch is
  `dependabot/github_actions/github-actions-2ee0f5b8bb` (at `107d32c`). Deleting it closes
  pull request 8 (GitHub Actions version bumps).
- Local branches to delete include the `feat/*` and `worktree-agent-*` branches. Agent
  worktrees live in `.claude/worktrees/`; some are locked (`git worktree remove -f -f`)
  and some hit the Windows long-path limit when removed.
- Not covered by the instruction, so left alone unless the owner says otherwise: binary
  files attached to the published GitHub Releases, and old blobs in git history.

## 3. Done and merged

### Process control, metrics, autostart, volumes (`codepack-system`)
- Process identity (pid + start time), CPU time, disk I/O counters, memory totals,
  `Sampler` for rates.
- Actions: lower/restore priority, suspend/resume, ask to close, kill, process tree.
  Only through `VerifiedTarget`, which holds a process handle (Windows) or pidfd (Linux).
- Protection: system and critical processes, codepack's own family, other users'
  processes, unidentified processes.
- Read-only autostart listing and disk volumes.
- Tests passed on Windows and on real Linux (Docker). macOS only type-checks.

### Pack module backend
- Single-file export: plan without writing, project tree, split by token limit, scope
  (all / uncommitted / since last export), per-file overrides, clipboard rendering.
- Fixed: the diff selection was ignored by the single-file export.
- `.7z` and `.rar` bundles can be read wherever `.zip` can, through one validated
  extractor.
- Export run comparison. CLI: `onefile --tree --split-tokens --changed --include
  --exclude --dry-run`, `history --compare BASE TARGET`.

### New crates
- `codepack-disk`: read-only usage scan, largest files, reclaimable directories.
  Fixed on review: OneDrive cloud folders are walked; only redirecting links are skipped.
- `codepack-environment`: developer tool versions, environment variables with secrets
  masked, `PATH` entries.

### User interface
- System: CPU and disk columns, sparklines, "What is slowing my PC?", action menu with
  confirmations, undo strip, port actions, developer-port filter.
- New modules Disk, Environment, Autostart (Alt+3 to Alt+5).
- Pack: split/tree/scope/plan controls, copy to clipboard, run comparison, per-project
  settings.
- First-run consent version 2. 243 frontend tests pass.

### Delivery
- `setup.exe` and `SETUP.txt` removed from the repository and ignored; the gate accepts
  their absence. The Inno Setup executable was removed from the legacy archive.
- macOS `.dmg` leg in the release workflow; secret-gated signing for Windows and macOS.
- Installer consent text covers process control and the new modules.

## 4. Desktop commands (finished after the pause was ordered)

The Tauri commands that connect the new interface to the backend are merged: all 55
command names the interface calls have a registered handler. Suspended processes are
resumed on window close, tray Quit and normal exit; `.7z`/`.rar` bundle commands, disk
scan, environment report and redacted autostart listing are wired. The application itself
has **not been launched** with these changes.

## 5. Remaining work, in order

1. **Real-window E2E tests** (`tauri-driver`, Linux CI workflow). Done on Windows
   (11 smoke tests, `apps/desktop/e2e`, run with the `e2e-real-window` script); the Linux
   workflow `e2e-linux.yml` is written but has not run yet. No project can be opened from
   a test (native folder dialog / OS drop only), so the export flow is not covered.
2. **macOS packaging check:** add a `workflow_dispatch` or push-triggered macOS packaging
   workflow, because the release leg has never run and its failure would block a release.
3. **Documentation** (all English):
   - `README.md`: installation, archive formats and the macOS bundle are already
     corrected; still missing are the new `onefile` and `history` flags and the new
     modules and process control.
   - `docs/architecture/overview.md`: new crates, process control, no installer in the
     repository, macOS bundle; drop the stale "Known debt" lines saying the MCP server
     ignores cancellation (done 2026-09-05, Q37) and that 7z/RAR bundles cannot be
     reopened.
   - `docs/architecture/invariants.md`: check the wording about the System module and I7.
   - `docs/__arch__/ROADMAP.md`: status lines (S14: Q44 reversed, macOS).
   - `docs/__arch__/open-questions.md`: **done 2026-11-29** — the owner decisions are
     recorded, Q44/Q46/Q48/Q54 updated, §6–§7 below became Q61–Q67, and every open
     question carries a recommendation. Q22 there must be settled before the rule-module
     updates below.
   - `.ai/project/10-project-map.md` (new crates), `12-domain-rules.md` (System module is
     no longer read-only; actions only through `VerifiedTarget`),
     `15-command-reference.md` (macOS, signing, `CODEPACK_TAURI_CONFIG`); add
     `.ai/CHANGELOG.md` entry and run `cargo xtask sync-agents` (the size budget is tight:
     29.9 of 30 KiB).
   - `CHANGELOG.md`: an unreleased section.
   - `.exportignore` comment still calls `setup.exe` a root duplicate.
   - `apps/desktop/src-tauri/installer/CONSENT.txt`: say that restoring a priority may be
     refused on Linux/macOS; its Windows wording is also shown on the macOS disk image.
   - `tests/golden/generate_reference.py` claims it needs no installed dependencies; it
     needs PySide6.
4. **Verification:** UI pass in the browser against the merged code; launch the real
   release build and exercise process actions on a throwaway process only; watch CI on
   Linux and macOS (never compiled there for the desktop crate).
5. The end-of-task steps in section 2, then watch CI on `main`.

## 6. Decisions still open for the owner

- **Auto-update:** not built. It breaks invariant I1 (network only for the AI API) and
  needs a signing key.
- **Code signing:** needs bought certificates. Secrets to create — Windows:
  `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD` (optional variable
  `WINDOWS_TIMESTAMP_URL`); macOS: `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
  `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`.
- Processes not on the protected list stay actionable (for example `Finder`, `Dock`,
  `plasmashell`); if codepack runs as root, most root daemons are actionable.

## 7. Known limitations and unverified points

Process control in the desktop application:

- If codepack crashes or is force-killed, or the user logs off, or on Unix receives
  `SIGTERM`/`SIGINT`, processes it suspended **stay suspended**; on Windows a restarted
  codepack then refuses to resume them. Persisting the list of suspended processes would
  fix this and should be done before the next release.
- A failed suspend whose rollback also fails is not recorded, so exit does not retry it.
- "Lower priority" on an already low process is recorded as lowered; undo raises it to
  normal.
- `open_local_port` rejects with `{ message }` only. A process that exits during "kill with
  child processes" is reported as a partial failure (`not_found`).

Pack:

- The `last_export` scope in the desktop app sees only exports recorded under the app's
  own spelling of the project path (`\\?\C:\...` on Windows), not runs recorded by the CLI.
- `copy_single_file` redacts secrets even in `full` mode; the file export in `full` mode
  does not.
- Autostart command redaction partly lives in the desktop shell
  (`commands/autostart/redact.rs`) and could move into `codepack-security`.

Other:


- Nothing new has run on macOS. Linux was run only for `codepack-system`.
- Network traffic per process is not available without administrator rights; the UI shows
  connection counts.
- Restoring a lowered priority is normally refused on Linux and macOS. On Windows,
  "resume" removes one suspension from every thread, including one codepack did not add.
- `.7z` files produced by 7-Zip itself are untested (only codepack's own); a folder entry
  inside a solid block may be refused. The 7z memory cap reads library `Debug` output —
  recheck on any `sevenz-rust2` upgrade.
- Disk: a link chosen as the scan root is refused; Maven `target` is not classified.
- The macOS release leg and every signing step can only be verified in CI with real
  certificates. An unsigned `.dmg` may be reported as damaged on Apple Silicon.
- Frontend build warns that the JavaScript bundle is above 500 kB.
- One timing flake was seen once in `codepack-reports`
  (`writes_txt_json_and_sarif_matching_codepack_security_own_writers`): two timestamps fell
  in different seconds.
- During this task one subagent pulled the official `rust:1.97.1-slim` Docker image to
  run Linux tests, without asking first, and removed it afterwards.

## 8. How to resume

```powershell
git checkout feat/modules-2.3
```

```powershell
pnpm install --frozen-lockfile
```

```powershell
cargo xtask gate
```

The cross-agent contracts used for this work were kept in a temporary session folder and
may be gone; the TypeScript types in `apps/desktop/ui/src/api/types/` are the contract now.
