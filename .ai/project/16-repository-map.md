# Repository Map: Crates, Apps, Tooling

<!-- tier: extended -->

> **Essence.** The crates under `crates/`, the desktop app's five modules, and the tooling areas — read it before placing code or adding a dependency, since the layering and the network rule are decided here.

Split out of `10-project-map.md` so the compiled `AGENTS.md` stays under its size budget
(owner decision 2026-11-29, Q22). Nothing was dropped.

## Rust workspace (`crates/`)

- `codepack-core` — domain types, configuration, paths, errors, progress, cancellation.
- `codepack-scanner` — tree walking, ignore rules, stack detection, export planning.
- `codepack-security` — export safety modes, secret redaction, the detector.
- `codepack-diff` — differential export and snapshots (via `git2`).
- `codepack-storage` — SQLite: history, snapshots, findings, migrations.
- `codepack-tokens` — bytes and tokens, budget mode.
- `codepack-reports` — insight reports, AI context packs, dashboard.
- `codepack-archive` — archive building (ZIP, 7z, and RAR through RARLAB's tool),
  splitting, restore; `.7z` and `.rar` bundles are readable too.
- `codepack-sanitize` — the sterile copy.
- `codepack-system` — processes, ports, volumes and autostart entries over each OS's own
  interfaces, plus guarded process actions (priority, suspend/resume, close, kill, kill
  tree) that only a `VerifiedTarget` can perform. It never opens a socket.
- `codepack-disk` — read-only disk usage: folder weight, largest files, reclaimable
  directories. No writes, no links followed.
- `codepack-environment` — tool versions, environment variables (secrets masked) and
  `PATH`. Local only.
- `codepack-ai`, `codepack-ai-api` — stage S13: offline handoff; the API path.
- `codepack-engine` — the eight-step pipeline and the single-file export.
- `codepack-cli` — headless binary. `xtask` — task runner and quality gate.

## Other areas

- `apps/desktop/ui` — React 19 + TypeScript + Vite + Tailwind CSS v4 + zustand frontend
  (pnpm workspace, vitest). Five modules under `src/modules/`: Pack, System, Disk,
  Environment, Autostart.
- `apps/desktop/src-tauri` — the Tauri shell (crate/binary `codepack-desktop`), a
  workspace member calling the domain crates and `codepack-engine` directly, beside the
  CLI rather than over it (BLUEPRINT §C.2). The webview holds **no filesystem
  permission** (`capabilities/default.json`); every file operation is a
  `#[tauri::command]`, reached only through `ui/src/api/client/` (over `api/tauri.ts`).
- `dev_tools_scripts_runner.py` (root) — a thin entry shim. `scripts/` — the Python
  dev-tools orchestrator: `runner/` and its JSON catalog, one directory per script with
  its own `config/*.json`, `_toolkit/` shared. Scripts never import each other.
- `docs/` — see the internal/external split in `10-project-map.md`. `.ai/`, `.claude/`,
  `.codex/` — assistant rules and workspaces.
