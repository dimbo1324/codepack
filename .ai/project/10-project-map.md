# Project: codepack

A cross-platform desktop application that turns a source folder into a **clean, safe
snapshot**: an archive plus a set of reports fit to hand to an AI assistant **and to a
human** (developer, team, junior, or a non-programmer technical stakeholder).

The core value is **preventing secret leakage** when a project is shared outward. This
is not an archiver and not a README generator: the product is about safe context
handoff with local-only analysis.

## Repository map

Rust workspace under `crates/`:

- `codepack-core` — domain types, configuration, paths, errors, progress, cancellation.
- `codepack-scanner` — tree walking, ignore rules, stack detection, export planning.
- `codepack-security` — export safety modes, secret redaction, the detector.
- `codepack-diff` — differential export and snapshots (via `git2`).
- `codepack-storage` — SQLite: history, snapshots, findings, migrations.
- `codepack-tokens` — bytes and tokens, budget mode.
- `codepack-reports` — insight reports, AI context packs, dashboard.
- `codepack-archive` — archive building (ZIP/7z/RAR via RARLAB's tool), splitting, restore.
- `codepack-sanitize` — the sterile copy.
- `codepack-system` — read-only process and port lists over OS interfaces.
- `codepack-ai`, `codepack-ai-api` — stage S13: offline handoff; the API path.
- `codepack-engine` — the eight-step pipeline and the single-file export.
- `codepack-cli` — headless binary. `xtask` — task runner and quality gate.

Other areas:

- `apps/desktop/ui` — React 19 + TypeScript + Vite + Tailwind CSS v4 + zustand frontend
  (pnpm workspace, vitest).
- `apps/desktop/src-tauri` — the Tauri shell (crate/binary `codepack-desktop`), a
  workspace member calling `codepack-engine` directly, beside the CLI rather than over it
  (BLUEPRINT §C.2). The webview holds **no filesystem permission**
  (`capabilities/default.json`); every file operation is a `#[tauri::command]`, reached
  only through `ui/src/lib/api/client.ts`.
- `dev_tools_scripts_runner.py` (root) — a thin entry shim. `scripts/` — the Python
  dev-tools orchestrator: `runner/` and its JSON catalog, one directory per script with
  its own `config/*.json`, `_toolkit/` shared. Scripts never import each other.
- `docs/` — see the internal/external split below. `.ai/`, `.claude/`, `.codex/` —
  assistant rules and workspaces.

## Internal vs external documents

Owner decisions 2026-07-30 (the split) and 2026-11-28 (all English). A document belongs
to exactly one audience.

**Internal — everything in `docs/__arch__/`.** For whoever builds this: `BLUEPRINT.md`
(the specification), `ROADMAP.md` (the plan and what is done), `open-questions.md` (owner
decisions), `codepack-main.zip` (the legacy implementation). No external document links
to them; rule modules and code comments may.

**External.** For whoever picks the product up: `README.md`, `CHANGELOG.md`,
`docs/architecture/overview.md`, `docs/architecture/invariants.md`. `README.md` is the
hub — it links every external document and no internal one.

## Language policy

- **Every file in the repository is English** (owner decision 2026-11-28): documents
  internal and external, `.ai/`, `.claude/`, `.codex/`, `CLAUDE.md`, `AGENTS.md`,
  `task-checklist.md`, code, comments, commit messages, test names. A `**Status.**` line
  in `ROADMAP.md` is English too.
- Localized UI strings and contract strings live in code, not in documents.
- **Reports to the owner in chat are Russian.**

## Documentation policy

- `docs/__arch__/BLUEPRINT.md` is the product specification; it changes only when the
  product intent changes, and only by owner agreement.
- `docs/__arch__/ROADMAP.md` is the plan and progress record; update it when a stage
  completes.
- The no-new-docs rule's exception (`03-scope-and-code-style.md`) names
  `docs/architecture/`, `README.md`, `CHANGELOG.md` and `ROADMAP.md`.

## Product guardrails

- **Privacy is absolute.** Analysis is local. Only `codepack-ai-api` reaches the
  network, from the front ends, on an explicit user action (I1).
- **The source is immutable.** Export never writes into the source project folder.
- **Bytes stay.** Byte-based size reporting is preserved everywhere it existed; tokens
  are an addition, never a replacement (owner decision).
- **Parity before novelty.** Within a stage, reproduce the legacy behavior first, then
  add new capability.
- **Stage order is binding** (`docs/__arch__/ROADMAP.md` §1, S0→S14). Skipping ahead
  requires an owner decision recorded in `docs/__arch__/open-questions.md`.
- **Artifact formats are backward compatible**; changing one requires bumping
  `schema_version`.
