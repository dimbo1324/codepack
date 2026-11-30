# Repository Map: Crates, Apps, Tooling

<!-- tier: extended -->

> **Essence.** The crates under `crates/`, the desktop app's seven modules, and the tooling areas — read it before placing code or adding a dependency, since the layering and the network rule are decided here.

Split out of `10-project-map.md` so the compiled `AGENTS.md` stays under its size budget
(owner decision 2026-11-29, Q22). Nothing was dropped.

## Rust workspace (`crates/`)

- `homedeck-core` — domain types, configuration, paths, errors, progress, cancellation.
- `homedeck-scanner` — tree walking, ignore rules, stack detection, export planning.
- `homedeck-security` — export safety modes, secret redaction, the detector.
- `homedeck-diff` — differential export and snapshots (via `git2`).
- `homedeck-storage` — SQLite: history, snapshots, findings, migrations.
- `homedeck-tokens` — bytes and tokens, budget mode.
- `homedeck-reports` — insight reports, AI context packs, dashboard.
- `homedeck-archive` — archive building (ZIP, 7z, and RAR through RARLAB's tool),
  splitting, restore; `.7z` and `.rar` bundles are readable too.
- `homedeck-sanitize` — the sterile copy.
- `homedeck-system` — processes, ports, volumes and autostart entries over each OS's own
  interfaces, plus guarded process actions (priority, suspend/resume, close, kill, kill
  tree) that only a `VerifiedTarget` can perform. It never opens a socket.
- `homedeck-disk` — read-only disk usage: folder weight, largest files, reclaimable
  directories. No writes, no links followed.
- `homedeck-environment` — tool versions, environment variables (secrets masked) and
  `PATH`. Local only.
- `homedeck-inventory` — a read-only inventory of this computer for a reinstall or a move
  (hardware, disks, network, software, developer tools, browsers, settings, data easy to
  lose) with backups, per OS; one result folder and `report.json`. Secrets only in its
  `SECRETS/` folder, never elevates, local commands only.
- `homedeck-ai`, `homedeck-ai-api` — stage S13: offline handoff; the API path.
- `homedeck-engine` — the eight-step pipeline and the single-file export.
- `homedeck-cli` — headless binary. `xtask` — task runner and quality gate.

## Other areas

- `apps/desktop/ui` — React 19 + TypeScript + Vite + Tailwind CSS v4 + zustand frontend
  (pnpm workspace, vitest). Seven modules under `src/modules/` (order in `registry.ts`):
  Pack, System, Disk, Environment, Autostart, Inventory (runs the inventory; its questions
  wait a minute and default to yes, and it opens the result folder), and the Guide.
- `apps/desktop/src-tauri` — the Tauri shell (crate/binary `homedeck-desktop`), a
  workspace member calling the domain crates and `homedeck-engine` directly, beside the
  CLI rather than over it (BLUEPRINT §C.2). The webview holds **no filesystem
  permission** (`capabilities/default.json`); every file operation is a
  `#[tauri::command]`, reached only through `ui/src/api/client/` (over `api/tauri.ts`).
- `dev_tools_scripts_runner.py` (root) — a thin entry shim. `scripts/` — the Python
  dev-tools orchestrator: `runner/` and its JSON catalog, one directory per script with
  its own `config/*.json`, `_toolkit/` shared. Scripts never import each other.
- `docs/` — see the internal/external split in `10-project-map.md`. `.ai/`, `.claude/`,
  `.codex/` — assistant rules and workspaces.
