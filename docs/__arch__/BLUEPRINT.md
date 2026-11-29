# BLUEPRINT — Project Exporter Desktop (homedeck, formerly codepack)

> **The product specification (single source of truth for intent).** What the previous
> version does (Part A), what is added (Part B), and how the Rust + Tauri rewrite is
> structured (Parts C–G). What is *actually built* lives in
> `docs/architecture/overview.md`; what is done lives in `ROADMAP.md`.

- **Product:** Project Exporter Desktop. Final name: `homedeck` (formerly `codepack`; renamed
  2026-11-29, see the decisions log). Names in this document that say `codepack` are the
  names of the time of writing.
- **Legacy version:** 1.0.1 — Python 3.11+ · PySide6 (Qt) · PyInstaller · Inno Setup · Windows only
- **Target stack:** Rust core · Tauri desktop shell · web frontend · SQLite · Windows / macOS / Linux
- **Written:** 2026-07-22 · **Translated to English:** 2026-11-28 (owner decision, Q52)
- **Status:** living document; changes only when product intent changes, by owner agreement

---

## 0. How to read this document

| Reader | Start with | Can skip |
|---|---|---|
| Non-technical stakeholder | §1, §2, §3 | §C.3, §D, §E |
| Junior developer | §1–§3, §A, §B | §E |
| Full-stack / senior | §A, §B, §C, §D | — |
| System / software architect | §A.1, §C, §D, §F, §G | §3 |
| Database architect | §A.11, §D | §A.10 |
| Mathematician / estimator | §E, §A.4, §A.8 | §A.10, §3 |
| Technical writer | §2, §3, §A.7, §B.9, appendices | §E |

Markers: **Plain words** — a jargon-free explanation; **Impl.** — an implementation
detail; **New** — a proposal that the legacy version did not have.

---

## 1. Vision

**Project Exporter Desktop** takes a project folder and turns it into a **clean, safe,
convenient snapshot**: an archive plus reports that are safe to hand to someone else.

**Plain words.** Zipping a folder to show it to a person or an AI (ChatGPT, Claude,
Codex) drags in gigabytes of build output (`node_modules`) and **secrets** — passwords,
keys, tokens. The application automatically:

1. drops junk and heavy directories;
2. finds and **redacts secrets** so they do not leak;
3. writes readable reports about the project (composition, health, risks);
4. packs everything into an archive and/or prepares text to paste into an AI chat.

Two audiences for the result:

- **Machines (AI assistants):** `AI_CONTEXT/`, `AI_PROMPTS/`, token estimates, model presets.
- **People (developers, teams, juniors, tech leads, non-technical stakeholders):**
  structure, health, security, dependency and architecture reports; an HTML dashboard;
  human-readable summaries.

> **Principle 1 — privacy.** All analysis is **local, without network**. Nothing leaves
> the machine without an explicit user action.
> **Principle 2 — the source is immutable.** The project folder is **never** modified;
> all work happens on a copy.

---

## 2. User scenarios

| Persona | Task | Uses |
|---|---|---|
| Solo developer | "Send the project to ChatGPT for review without leaking secrets" | ChatGPT preset, safe mode, redaction, clipboard |
| Senior / tech lead | "Full context in Claude for a refactor" | Claude Code preset, `ai_review` profile, git patch, dependency graph |
| Team | "One export policy for everyone" | `.exportignore`, profiles, (New) project config |
| Security auditor | "Find secrets and risky patterns before publishing" | security profile, SARIF, security scan, risk preview |
| New joiner | "Understand an unfamiliar project quickly" | onboarding preset, runbook, architecture map, key files |
| Non-technical stakeholder | "What is this project and is it healthy?" | HTML dashboard, health score, summary, (New) readable overview |
| CI / automation | "Generate AI context on every PR" | (New) CLI / headless mode |

---

## 3. Glossary

| Term | Meaning |
|---|---|
| Export / snapshot | The set of files and reports the application produces from a project. |
| Text dump | One large text file concatenating every text file of the project. |
| Stack | The project's technologies (Node.js, Python, Go, Rust, …). |
| Token | A unit of text an AI works in (about 3–4 characters). Models have token limits. |
| Context window | How many tokens a model accepts at once (e.g. 200,000). |
| Secret | A password, API key, access token or private key. |
| Redaction | Replacing a secret with `<REDACTED>`. |
| Staging | A temporary folder where the copy is assembled before packing. |
| Diff / differential export | Exporting only what changed. |
| SARIF | A standard format for security findings that other tools read. |
| Manifest | A JSON file describing exactly what went into the export. |
| LOC | Lines of code. |
| Health score | A points-based assessment of project health. |
| Tauri | Desktop technology: web UI plus a Rust core. |
| Crate | A Rust package/library. |

---

# PART A. WHAT THE LEGACY VERSION DOES (1.0.1)

## A.1 Architecture (layers)

Directory map of `src/project_exporter_desktop/`:

```mermaid
flowchart TD
    subgraph GUI["gui/ — interface (PySide6/Qt)"]
        MW[main_window.py]
        PAGES[pages/*: project, settings, security,\npreview, run, result, history, analytics]
        WORK[workers.py — background threads]
        SIDE[components/sidebar.py]
    end
    subgraph SERVICES["services/ — business logic"]
        EXP[exporter.py — 8-step orchestrator]
        COPY[copy_service.py]
        POLICY[export_policy.py]
        IGNORE[export_ignore.py]
        PLAN[export_plan.py]
        DIFF[diff_service.py]
        INCR[incremental.py]
        ARCH[archive_service.py]
        STACK[stack_detector.py]
        HIST[export_history.py]
        PROF[export_profiles.py]
        RISK[risk_preview.py]
        PROMPT[prompt_builder.py]
        ANALYT[analytics_service.py]
    end
    subgraph REPORTS["reports/ — report generation"]
        STRUCT[structure_report.py]
        GITR[git_report.py]
        DUMP[text_dump_report.py]
        META[metadata.py]
        INS[insights/* — ~30 analysis modules]
    end
    subgraph UTILS["utils/"]
        PATHU[path_utils]
        TEXTU[text_utils — redaction, reading]
        TOKU[token_counter]
        TIMEU[time_utils]
        INVU[inventory]
    end
    CFG[config.py + constants.py + models.py + i18n.py + version.py]

    GUI --> SERVICES
    SERVICES --> REPORTS
    SERVICES --> UTILS
    REPORTS --> UTILS
    GUI -.-> CFG
    SERVICES -.-> CFG
    REPORTS -.-> CFG
```

**Key decoupling:** the GUI knows `services`; `services`/`reports` **do not know the
GUI**. The only link is a `Queue[str]` (log/progress) and a `threading.Event`
(cancellation), which makes the core headless-capable — the basis for a CLI and the Rust port.

**Impl.** About 13,400 lines of Python, ~85 modules, 22 test modules.

---

## A.2 The 8-step export pipeline (`services/exporter.py`)

`ProjectExporter` runs on a background thread; progress and logs go through a queue,
cancellation through `cancel_event`.

```mermaid
flowchart LR
    S1["1. Export plan\n(included/excluded, size estimate)"] --> S2["2. Copy\n(safe filters, diff set)"]
    S2 --> S3["3. Structure report\n(directory tree)"]
    S3 --> S4["4. Git report\n(status, commits, opt. patch)"]
    S4 --> S5["5. Text dump\n(+ developer context header)"]
    S5 --> S6["6. Extended analytics\n(~30 insight reports)"]
    S6 --> S7["7. manifest.json + INDEX.md"]
    S7 --> S8["8. Pack ZIP / ZIP set"]
```

Exact sequence and side effects (from `run()`):

1. **Plan** (`build_export_plan`): walk the tree honouring `IGNORED_DIR_NAMES`, stack
   exclusions, `.exportignore` and the diff set. Writes `28_export_plan.json/.md` and
   `29_export_comparison_report.md`; logs included/excluded/estimated.
2. **Copy** (`copy_project`): copy to `staging/<project>/…` applying the safe mode, the
   diff/incremental set and user include/exclude overrides. Symlinks are skipped.
3. **Structure** (`write_structure_report`): a PowerShell-like tree of the copy.
4. **Git** (`write_git_report`): a read-only snapshot of the **original** (not the copy) —
   status, recent commits, optional patch, redacted.
5. **Text dump** (`write_text_dump`): all text files concatenated. A configured
   **developer context** is inserted at the **top** as its own header.
6. **Analytics** (`write_project_insight_reports`): insight reports per profile (§A.7)
   plus `AI_CONTEXT/`, `AI_PROMPTS/`, the HTML dashboard, `CUSTOM_PROMPT.md`.
7. **Metadata** (`write_manifest`, `write_index_md`): machine- and human-readable indexes.
8. **Archive** (`build_final_archives`): one ZIP or a logically split set (§A.8). The
   manifest is refreshed before and after archiving through `pre_archive_hook`.

**After the pipeline:** append to **export history** (a SHA-256 snapshot, successful runs
only); estimate the result size in **tokens**; delete staging unless "keep staging" is on.

**Impl.** `cancel_event` is checked after each step. A cancelled run keeps what was
produced but does not overwrite history or the snapshot baseline.

---

## A.3 Configuration model (`config.py`)

One `Config` dataclass serialized to JSON (`~/.project_exporter_desktop.json`):

| Field | Type | Default | Purpose |
|---|---|---|---|
| `last_root` | str | `~` | Last selected project folder |
| `text_file_size_limit_enabled` | bool | false | Whether a text-file size limit applies |
| `max_text_file_mb` | int | 5 | Text-file size threshold (MB) |
| `redact_secrets` | bool | true | Redact secrets |
| `keep_staging_folder` | bool | false | Keep the temporary folder |
| `include_project_in_zip` | bool | true | Put the project copy in the ZIP |
| `extra_ignored_dirs` | list | [] | Extra excluded directories |
| `export_profile` | str | `full` | Export profile (§A.7) |
| `safe_export_mode` | str | `safe` | Safety mode: safe/balanced/full |
| `zip_part_limit_mb` | int | 512 | Hard archive part limit |
| `diff_export_mode` | str | `all` | Diff mode: all/last_export/git_ref/uncommitted |
| `diff_base_ref` | str | `HEAD` | Git diff base |
| `diff_target_ref` | str | `""` | Git diff target |
| `include_git_patch` | bool | false | Include a git patch |
| `custom_excluded_files` | list | [] | User file exclusions |
| `custom_excluded_extensions` | list | [] | User extension exclusions |
| `always_include_files` | list | [] | Always include these files |
| `always_include_dirs` | list | [] | Always include these directories |
| `incremental_export_enabled` | bool | false | Incremental mode |
| `developer_context` | str | `""` | Task text placed at the top of the AI dump |
| `theme` | str | `system` | system/light/dark |
| `watch_enabled` | bool | false | Watch mode |
| `watch_clipboard_auto_update` | bool | false | Auto-refresh the clipboard on change |
| `ui_zoom` | float | 1.0 | Interface scale (0.7–1.5) |
| `language` | str | `ru` | Interface language: ru/en |
| `prompt_goals` | list | [architecture_review, bug_hunt, write_tests] | Prompt-generation goals |

**Impl.** Raw values pass through `normalized_*` methods that fall back to safe defaults
for unknown values. Legacy settings are migrated (`_migrate_legacy_settings`). Settings
can be exported/imported as a file. A second file, `~/.project_exporter_profiles.json`,
holds user export profiles.

---

## A.4 Security (the core value)

Three independent mechanisms.

### A.4.1 Safe export modes (`export_policy.py`)

Decide which files are **not copied at all**:

| Mode | Excludes |
|---|---|
| **safe** (strict) | secrets, private keys, local databases, dumps, archives; suffixes `key,pem,p12,pfx,crt,cer,keystore,jks,db,sqlite,sqlite3,bak,dump,backup,7z,rar,tar,gz,xz,zip`; names matching secret/credential/private |
| **balanced** | only hard credentials and keys (`.env` files except examples; suffixes `key/pem/…,bak,dump,backup`) — more configuration survives |
| **full** | nothing (private/local exports only) |

`.env.example` and `.env.sample` are templates and **not** excluded; a real `.env` is.

### A.4.2 Content redaction (`text_utils.redact_secrets`)

Lines of included files pass through regexes and secrets become `<REDACTED>` — in the
ZIP dump and on the **clipboard** fast path. Patterns (`constants.py`):

- `API_KEY | SECRET | TOKEN | PASSWORD | PASS | PRIVATE_KEY` with a value after `:`/`=`;
- `BEARER <token>` (≥16 characters).

### A.4.3 Heuristic scanner (`reports/insights/security.py`) — "Enhanced Security Scan v3"

Writes a human `.txt` plus machine `.json` and **`.sarif`**. Finds:

- **Sensitive-looking files** by name/suffix (`.env`, `id_rsa`, `*.pem`, `credentials.json`…).
- **Secret-like lines** with confidence levels: `critical` — `-----BEGIN … PRIVATE KEY-----`;
  `high` — a `SECRET_PATTERNS` match; `medium` — assignment to a secret-like key; `low` —
  a keyword outside a comment. The scanner ignores its own pattern-definition lines.
- **Risky code patterns** — `eval()/exec()`, `subprocess(shell=True)`, `pickle.load`,
  `yaml.load`, JS `eval`, `innerHTML=`, `document.write`, tokens in `localStorage`.

SARIF output makes findings usable in GitHub Code Scanning and other SAST tools.

> **Honest caveat (from the report itself):** this is a **heuristic**, not a
> professional secret scanner/SAST — exactly what §B.1 strengthens.

---

## A.5 Stack detection (`stack_detector.py`)

Marker files in the root determine the stack and **which extra directories to exclude**:

| Stack | Markers | Excluded directories |
|---|---|---|
| Node.js | `package.json` | node_modules, .next, .nuxt, .turbo, .expo, out … |
| Python | `requirements.txt`, `pyproject.toml`, `setup.py`, `Pipfile` | .venv, venv, __pycache__, .mypy_cache, .tox, *.egg-info … |
| Go | `go.mod` | vendor |
| Rust | `Cargo.toml` | target |
| Java/Maven | `pom.xml` | target, .mvn |
| Java/Gradle | `build.gradle(.kts)` | build, .gradle, .idea |
| .NET/C# | `*.csproj`, `*.sln` | bin, obj, .vs |
| Flutter/Dart | `pubspec.yaml` | .dart_tool, build |
| PHP/Composer | `composer.json` | vendor |
| Ruby | `Gemfile` | .bundle, vendor/bundle |
| iOS/Swift | `Package.swift`, `*.xcodeproj` | .build, DerivedData |
| Android | `AndroidManifest.xml` | build, .gradle, .idea |

**Impl.** Several stacks may match (monorepo); the primary one has the most matched markers.

---

## A.6 Differential and incremental export (`diff_service.py`, `incremental.py`)

| Mode | How changes are determined |
|---|---|
| **all** | no filter — the whole selected project |
| **last_export** | SHA-256 of current files vs the **snapshot of the last successful export** |
| **git_ref** | `git diff --name-status --find-renames <base>..HEAD` |
| **uncommitted** | `git status --porcelain=v1 -z` (working tree + new files) |

**Impl.** A snapshot (`snapshot_project`) stores `sha256`, `size`, `loc`, `mtime_ns` per
file. Hashing streams in 1 MB chunks. Git output is parsed on NUL separators (`-z`).
Deleted files are recorded in the manifest but not copied. Sets combine in
`exporter.combined_selected_paths`: diff ∩ incremental, then user force-include/-exclude.

---

## A.7 Analytics — ~30 insight reports (`reports/insights/`)

`orchestrator.py` runs report plugins; each is bound to a set of profiles and runs only
when the active profile is among them (`full` runs everything).

| Profile | Purpose |
|---|---|
| `quick` | short overview, run instructions, key files, project profile |
| `full` | every report and the AI context |
| `ai_review` | everything for an AI to understand and safely change the code |
| `security` | config, dependencies, git, code quality, security |
| `minimal` | compact overview for light handoff |

Report catalogue (`REPORT_DESCRIPTIONS`):

| File | Contents |
|---|---|
| `PROJECT_PROFILE.json` | Machine-readable project passport: stack, commands, entry points, capabilities, risk level |
| `01_summary.txt` | Overview: stack, language counts, largest files |
| `02_file_statistics.txt` | Files by extension, deepest paths, empty/suspicious files |
| `03_dependencies.txt` | Dependencies from package.json/requirements/go.mod/Cargo.toml |
| `04_scripts.txt` | npm/pnpm scripts, Makefile targets, Docker commands |
| `05_git_deep.txt` | Extended read-only git (branches, remotes, diff, ls-files) |
| `06_security_scan.txt/.json/.sarif` | Secret and risky-code scanner (§A.4.3) |
| `07_todo_fixme.txt` | TODO/FIXME/HACK/XXX/DEPRECATED markers |
| `08_code_metrics.txt` | LOC, comment ratio, files >500/1000 lines |
| `09_config.txt` | Config files found and a capability checklist |
| `10_docker.txt` | Dockerfile/compose service map |
| `11_routes_and_pages.txt` | Heuristic UI map: routes, pages, components |
| `12_ai_context_pack.md` | Ready summary to paste into an AI |
| `13_runbook.md` | Setup/run/test/Docker instructions |
| `14_dependency_graph.md/.mmd` | Internal import graph (Markdown + Mermaid) |
| `15_architecture_report.md` | Layered architecture map and extension points |
| `16_key_files_report.md` | Ranked most important files with reasons |
| `17_code_quality_report.md` | Large files, long functions, duplication |
| `18_api_surface_report.md` | Candidate backend routes and frontend HTTP calls |
| `19_frontend_report.md` | Components, hooks, routes, stores, forms |
| `20_backend_report.md` | APIs, services, models, repositories, migrations, jobs |
| `21_git_timeline_report.md` | Recent commits, contributors, file churn |
| `22_project_health_report.md` | Health score: architecture, security, maintainability, docs, AI readiness |
| `23_refactoring_opportunities.md` | Prioritized refactoring candidates |
| `24_architecture_map.md` | Layer map + entry points + Mermaid |
| `25_large_files_report.md` | Large files/folders inspector |
| `26_dependency_intelligence.md` | Package managers, lock files, dependency hygiene |
| `27_archive_plan.md` | Archive plan: one ZIP or logical parts |
| `28_export_plan.md` | Pre-copy plan: included/excluded, warnings |
| `29_export_comparison_report.md` | Comparison with the previous successful export |
| `REPORT_DASHBOARD.html` | Local HTML dashboard for navigating reports |
| `AI_CONTEXT/` | Multi-file context for ChatGPT/Codex |
| `AI_PROMPTS/` | Ready prompts: review, refactor, security, bug hunt |

**Impl.** One failing report does not fail the export: `ERROR_<name>.txt` with the
traceback is written instead. The plugin catalogue is serialized to `REPORT_PLUGINS.json`
— the seed of a public plugin API (§B.10).

---

## A.8 Archiving (`archive_service.py`)

- **Compression:** ZIP (`ZIP_DEFLATED`, level 6).
- **Hard part limit:** 512 MB; **target part size:** 500 MB; 8 MB reserved for ZIP overhead.
- **Logical grouping** (`classify_archive_group`): files are assigned to groups
  (`00_metadata`, `01_reports`, `02_ai_context`, `03_ai_prompts`, `20_tests`, `30_docs`,
  `40_python_source`, `41_frontend_source`, `42_backend_or_system_source`,
  `50_config_and_locks`, `60_assets`, `70_data`, …) and packed per group.
- **Split:** when the estimate exceeds the target, a set of parts
  `<bundle>_part_001_<group>.zip`. If even a single written ZIP exceeds the limit, it is
  rebuilt as parts.
- **Restore:** a part set gets `ARCHIVE_SET_MANIFEST.json`, `RESTORE_INSTRUCTIONS.md` and
  **`restore_archives.py`**, path-traversal safe on extraction.

---

## A.9 Export history and snapshots (`export_history.py`)

Every successful (and, flagged, cancelled) export appends a record: time, project name,
root, profile, safe mode, diff mode, result, archive list, copy statistics, **token
estimate**, the full **SHA-256 snapshot** and its statistics. The snapshot is the
baseline for `last_export`; cancelled/failed runs **do not** overwrite it. The History
page browses and compares snapshots.

---

## A.10 Graphical interface (`gui/`)

- **8-page wizard:** Project → Settings → Security → Preview → Log → Result → History →
  Analytics (side navigation).
- **Preview:** a file tree with *included / excluded / warning* states and manual overrides.
- **Background work** (`workers.py`): export on a separate thread, streamed progress/log, cancel.
- **System tray:** quick export, open, quit.
- **Watch mode:** watch the project, optionally auto-refresh the clipboard.
- **Themes:** light/dark/system.
- **UI zoom:** Ctrl +/−/0 (numpad too), persisted; shortcuts bound to the View menu and
  surviving a language switch.
- **RU/EN** (`i18n.py`) switchable without restart: menus, labels, buttons, dialogs,
  standard Yes/No/OK, file-dialog filters, validation messages, history, clipboard headers.

> **Limitation:** report **contents** and **log progress lines** are always Russian —
> pipeline artifacts, not interface elements. See §B.6.

---

## A.11 Data storage (legacy)

No database — flat files:

| Data | Where | Format |
|---|---|---|
| Settings | `~/.project_exporter_desktop.json` | JSON (`Config`) |
| Export profiles | `~/.project_exporter_profiles.json` | JSON |
| History + snapshots | history file | JSON (list of records) |
| Logs | `%LOCALAPPDATA%\ProjectExporterDesktop\logs` | text |
| Export artifacts | Desktop / chosen folder | ZIP + reports |

**Problems** (motivation for §D): history with SHA-256 snapshots grows linearly and is
read/written whole as one JSON; no indexes, transactions or partial queries; concurrent
access is unprotected. The rewrite moves to **SQLite** (§D).

---

## A.12 Build, distribution, tests

- **From source:** `python main.py` or `python -m project_exporter_desktop`.
- **EXE:** PyInstaller (`tools/build_exe.py` → `dist/ProjectExporterDesktop.exe`).
- **Installer:** Inno Setup 6 (`tools/build_setup.bat`).
- **Test gate:** `ruff format --check` → `ruff check` → `pytest` → `compileall` →
  `smoke_export.py`. 22 test modules (policies, diff/incremental, stack detector, i18n,
  path validation, token counter, metadata, …).
- **Lint:** ruff `E,F,I,UP,B`, line length 100, target py311.

---

# PART B. NEW CAPABILITIES

> Modernization principle: **nothing existing is thrown away** — it is extended. Byte
> sizes **stay** everywhere; tokens are added beside them.

Priorities: **P0** first (highest leverage), **P1** strong improvement, **P2** valuable,
**P3** polish.

## B.1 (P0) A real secret detector

Add two layers to the keyword heuristic (§A.4):

1. **Provider signatures** (high precision): AWS access key `AKIA[0-9A-Z]{16}` and AWS
   secret (by context); GitHub `ghp_`, `gho_`, `ghu_`, `ghs_`, `github_pat_`; Google API
   `AIza[0-9A-Za-z\-_]{35}`; Slack `xox[baprs]-…`; Stripe `sk_live_`, `rk_live_`;
   OpenAI-compatible `sk-…`, Anthropic `sk-ant-…`; Telegram bot `\d{8,10}:[A-Za-z0-9_-]{35}`;
   JWT `eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+`; PEM private keys (keep).
2. **Entropy analysis** (Shannon, §E.2) — catches random secrets **without** a keyword.

Each finding carries `rule_id`, `severity`, `confidence`, in the existing `.json` and
`.sarif`. **No network validation** of secrets. **For people too:** a readable "how many
and which secrets" summary in the dashboard and human report, not only SARIF.

## B.2 (P1) Tokens beside bytes (bytes stay)

`token_counter.py` uses `T ≈ B / 3.5`. Refine, never replace:

- show **both bytes and tokens** wherever size appears (Preview, Result, history);
- **per-file** token estimates in Preview;
- a calibrated coefficient per content type (§E.1); optionally an exact BPE tokenizer;
- move `MODEL_CONTEXT_LIMITS` into an **updatable JSON** file, with windows up to 1M tokens.

## B.3 (P1) Fit to budget

The user sets a budget (e.g. 200K tokens); the application **prioritizes files** using the
existing ranking (`16_key_files_report`, `22_project_health_report`) and includes the
important ones. Greedy selection math: §E.5.

## B.4 (P0 for the rewrite) Cross-platform

Windows only → Windows / macOS / Linux, a consequence of Tauri + Rust (§C). Requires
abstractions for paths, tray, autostart and settings locations (§D.4).

## B.5 (P1) CLI / headless mode

```bash
codepack export ./my-project --preset claude --budget 200k --out dump.zip --json
```

Opens CI/CD use (pre-commit, GitHub Actions, scripts). One engine for GUI and CLI.

## B.6 (P2) Localized reports and log lines

Reports and progress are hard-coded Russian (§A.10). Route them through the same i18n as
the UI (at least RU/EN), with an "artifact language" separate from the interface language.

> **Owner decision (Q12):** artifacts stay English; the interface is localized. The pilot
> on `01_summary.txt` and the text-dump header stays as it is.

## B.7 (P2) Project config in the repository

Besides the global settings file, a **versioned** `.codepack.toml`/`.yaml` at the project
root so a team shares one rule set; an extension of `.exportignore`.

## B.8 (P2) Direct AI integration (explicit user action only)

"Send to Claude/ChatGPT" with the user's key: build context → ask → show the answer in
the app. **Only on an explicit action**; the key lives in the OS secure store (§D.4);
private by default.

## B.9 (P1) Human-oriented results

The result is for people too:

- **New** a readable overview report (PDF/HTML) "What is this project" — stack, size,
  health, risks, diagrams — without reading code;
- **New** an "explain in plain words" dashboard section;
- **New** a team review mode — diff-focused export + reviewer checklist + `file:line` links;
- **New** an onboarding track — "where to start reading" (key files + runbook + architecture map);
- **New** an interactive dashboard — filters, search, sorting, a rendered dependency graph;
- **New** diagram export (architecture map, dependency graph) to SVG/PNG.

> **Owner decision (Q19):** diagrams stay as fenced ` ```mermaid ` blocks for Markdown
> viewers (GitHub, GitLab, VS Code); no renderer is vendored into the dashboard, and diagram
> export is out of scope.

## B.10 (P3) Engineering quality and ecosystem

- a public plugin API for insight reports (`REPORT_PLUGINS.json` exists);
- static typing (in Rust, guaranteed by the compiler);
- a secret-detector test corpus (masked real token formats) with precision/recall metrics;
- code signing (removes the SmartScreen warning) and macOS notarisation;
- incremental watch with a cached snapshot.

---

# PART C. TARGET ARCHITECTURE (Rust + Tauri)

## C.1 Why Rust + Tauri

Tauri = a modern web UI in the system webview + a fast, safe Rust core. Compared with
Python + Qt: one codebase for three OSes; a small, fast binary (no Python runtime);
memory safety and fearless concurrency for parallel walking, hashing and scanning; strict
typing that catches errors at compile time.

## C.2 High-level structure

```mermaid
flowchart TB
    subgraph FE["Frontend (webview) — TypeScript"]
        UI[UI: pages, dashboard, preview]
        STATE[State + i18n]
    end
    subgraph TAURI["Tauri bridge"]
        CMD[commands (invoke)]
        EVT[events (progress/log)]
    end
    subgraph CORE["Rust core (workspace)"]
        direction TB
        C_CFG[crate: config]
        C_SCAN[crate: scanner — walk, stack, ignore]
        C_SEC[crate: security — signatures + entropy]
        C_DIFF[crate: diff — git2 + snapshots]
        C_REP[crate: reports/insights]
        C_ARC[crate: archive — zip, split]
        C_TOK[crate: tokens — bytes + tokenizer]
        C_DB[crate: storage — SQLite/rusqlite]
        C_ENG[crate: engine — pipeline orchestrator]
    end
    FE <--> TAURI
    TAURI <--> C_ENG
    C_ENG --> C_SCAN & C_SEC & C_DIFF & C_REP & C_ARC & C_TOK & C_DB & C_CFG
```

- The **frontend** talks to the core only through Tauri `invoke` (commands) and listens to
  **events** (progress, log lines) — the direct analogue of `Queue[str]`.
- The **Rust core** is a cargo workspace of independent crates, tested without a UI and
  reused by the **CLI** (§B.5) — just another binary over `engine`. The CLI and the
  desktop shell sit side by side over the engine, neither wrapping the other.

## C.3 Python → Rust mapping

| Legacy (Python) | Target (Rust) | Key crates |
|---|---|---|
| `services/exporter.py` | crate `engine` | — |
| `os.walk` + `path_utils` | crate `scanner` | `ignore`, `walkdir` |
| `stack_detector.py` | `scanner::stack` | — |
| `export_ignore.py` (fnmatch, `.exportignore`) | `scanner::ignore` | `globset`, `ignore` |
| `export_policy.py` | `security::policy` | — |
| `text_utils.redact_secrets` + `insights/security.py` | crate `security` | `regex`, `aho-corasick` |
| `diff_service.py` (git subprocess) | crate `diff` | `git2` (libgit2, no subprocess) |
| SHA-256 hashing | `diff::snapshot` | `sha2` |
| `archive_service.py` | crate `archive` | `zip`, `flate2` |
| `token_counter.py` | crate `tokens` | `tiktoken-rs` (optional) |
| `reports/insights/*` | crate `reports` | `serde`, `tera`/`askama` |
| JSON settings/history | crate `storage` | `rusqlite`/`sqlx`, `serde_json` |
| `i18n.py` | frontend i18n + `reports::i18n` | `fluent` (optional) |
| PySide6 GUI | Tauri + webview | `tauri` |
| threads + Queue | `rayon` + channels | `rayon`, `crossbeam` |
| PyInstaller/Inno Setup | `tauri build` | tauri bundler (msi/nsis/dmg/AppImage/deb) |

## C.4 Concurrency model

- **Walking and hashing:** data-parallel with `rayon` (`par_iter`), near-linear speed-up
  on multicore machines (Python is GIL-bound).
- **Progress/log:** from workers to the UI over a channel (`crossbeam-channel`) → Tauri events.
- **Cancellation:** `Arc<AtomicBool>` (analogue of `threading.Event`), checked between
  steps and inside parallel loops.

## C.5 Frontend stack (recommendation)

Light and predictable: **TypeScript + Svelte (or React) + Vite**; Mermaid rendered in the
browser; dark/light theme following the system. Strict isolation: the UI has no
filesystem access, only Rust commands (Tauri's default security). *Implemented first in
Svelte (S11); rewritten in React in 2026-11 — see Q57.*

---

# PART D. DATA MODEL

## D.1 Why a database instead of JSON

Moving history/snapshots/cache to **SQLite** (embedded, serverless, cross-platform) gives
transactions, indexes, partial reads, safe concurrent access and controlled growth.
Settings may stay in a file **or** move to SQLite.

## D.2 Schema

```mermaid
erDiagram
    PROJECT ||--o{ EXPORT_RUN : has
    EXPORT_RUN ||--o{ RUN_FILE : contains
    EXPORT_RUN ||--o{ FINDING : produces
    EXPORT_RUN ||--o{ ARCHIVE_PART : yields
    PROJECT ||--o{ SNAPSHOT : baseline
    SNAPSHOT ||--o{ SNAPSHOT_FILE : records

    PROJECT {
      integer id PK
      text root_path UK
      text name
      text primary_stack
      integer created_at
      integer last_export_at
    }
    EXPORT_RUN {
      integer id PK
      integer project_id FK
      integer started_at
      integer finished_at
      text profile
      text safe_mode
      text diff_mode
      integer files_copied
      integer bytes_total
      integer tokens_est
      integer redacted_count
      integer cancelled
      text result_path
    }
    RUN_FILE {
      integer id PK
      integer run_id FK
      text rel_path
      integer size_bytes
      integer loc
      text status
      text group_name
    }
    FINDING {
      integer id PK
      integer run_id FK
      text type
      text severity
      text confidence
      text rule_id
      text file
      integer line
      text message_redacted
    }
    ARCHIVE_PART {
      integer id PK
      integer run_id FK
      integer part_index
      text archive_name
      integer compressed_bytes
      text groups
    }
    SNAPSHOT {
      integer id PK
      integer project_id FK
      integer run_id FK
      integer created_at
      integer file_count
      integer bytes_total
    }
    SNAPSHOT_FILE {
      integer id PK
      integer snapshot_id FK
      text rel_path
      text sha256
      integer size_bytes
      integer loc
      integer mtime_ns
    }
```

## D.3 Indexes, integrity, migrations

- **Indexes:** `PROJECT(root_path)` UNIQUE; `EXPORT_RUN(project_id, started_at)`;
  `SNAPSHOT_FILE(snapshot_id, rel_path)`; `FINDING(run_id, severity)`.
- **Integrity:** `PRAGMA foreign_keys = ON`; cascading delete of runs with their
  files/findings/parts.
- **Performance:** `PRAGMA journal_mode = WAL`; snapshot files inserted in one transaction.
- **Migrations:** a `schema_version` table; careful `ALTER`/recreate; **import of legacy
  JSON history** on the first run (backward compatibility, §G).
- **Retention:** keep the last N runs per project, configurable, plus cleanup.

## D.4 Settings and secrets storage

| What | Windows | macOS | Linux |
|---|---|---|---|
| Settings/DB | `%APPDATA%\codepack` | `~/Library/Application Support/codepack` | `~/.config/codepack` |
| Logs | `%LOCALAPPDATA%\codepack\logs` | `~/Library/Logs/codepack` | `~/.local/state/codepack` |
| API keys (§B.8) | Credential Manager | Keychain | Secret Service |

**Impl.** Paths are resolved by hand from environment variables
(`APPDATA`/`LOCALAPPDATA`/`HOME`/`USERPROFILE`/`XDG_*`), without the `directories`/`dirs`
crate, which pulls an MPL-2.0 dependency (`option-ext`); the owner chose to avoid copyleft
rather than allow the licence (decision 2026-07-22). OS secrets use `keyring`.
**API keys are never written to ordinary settings files.** (Later refinements: on Linux
the database lives under `$XDG_DATA_HOME/codepack` and logs honour `$XDG_STATE_HOME` —
see Q49.)

## D.5 Artifact formats (contracts stay)

External formats stay **backward compatible**: `PROJECT_PROFILE.json`, `manifest.json`,
`06_security_scan.json`, **SARIF 2.1.0**, `ARCHIVE_SET_MANIFEST.json`, each versioned with
a `schema_version` field.

---

# PART E. MATHEMATICAL APPENDIX

## E.1 Token estimation

**Legacy:** for a file of `B` bytes
$$T \approx \left\lceil \frac{B}{3.5} \right\rceil, \quad T \ge 1.$$
(The legacy code actually uses `max(1, round(B/3.5))`; the archive wins over this
formula — see `ROADMAP.md` S6.)

This is coarse: 3.5 bytes/token suits ASCII English code, but Cyrillic in UTF-8 takes ~2
bytes per character, so the estimate is **inflated** several-fold.

**Refinement (bytes stay the basis).** With `k` characters per token and `b` bytes per
character:

$$T \approx \frac{C}{k} = \frac{B}{b \cdot k},$$

where `C` is the character count, `b` ≈ 1.0 for ASCII code and ≈ 1.9 for UTF-8 Cyrillic,
and `k` ≈ 3.6–4.0 for ASCII code. Calibrating `k` and `b` per file type is markedly more
accurate **without abandoning bytes**. **Exact path (optional):** a BPE tokenizer
(`tiktoken-rs`).

## E.2 Shannon entropy for secret detection (§B.1)

For a candidate string `s` with character frequencies `p_i`:

$$H(s) = -\sum_{i} p_i \log_2 p_i \quad \text{[bits/character]}.$$

**Thresholds (candidate selection heuristic):** base64-like secrets `H ≳ 4.0` at length
`≥ 20`; hex-like `H ≳ 3.0` at length `≥ 32`. Combine with an alphabet check (share of
`[A-Za-z0-9+/=_-]`) and length to reject ordinary words. High entropy **plus** context
(`=`, `:`, a variable name) raises `confidence`.

**Plain words.** A real secret looks random (high entropy); ordinary text is predictable.

## E.3 Detector false-positive assessment

Measured on a corpus (§B.10):

$$\text{Precision} = \frac{TP}{TP+FP}, \quad \text{Recall} = \frac{TP}{TP+FN}, \quad
F_1 = 2\cdot\frac{P\cdot R}{P+R}.$$

§B.1 aims to raise **recall** with signatures and entropy without lowering **precision**.

## E.4 Bin-packing archive parts (§A.8)

Splitting is a variant of **bin packing** (NP-hard in general). The legacy heuristic is
≈ **First-Fit by group** with target `target`: sort by group, fill each part up to
`target` (500 MB), give a file `≥ target` its own part. The part count `m` is bounded by
$$m \le \left\lceil \frac{\sum_i s_i}{\text{target}} \right\rceil + g,$$
where `g` is the number of groups. Optional improvement: **First-Fit Decreasing** (sort by
decreasing size) with the classic bound $FFD \le \tfrac{11}{9}\,OPT + \tfrac{6}{9}$ (Q14).

## E.5 Greedy selection under a token budget (§B.3)

Fitting into `T_max` is a **0/1 knapsack** (value = file importance `v_i`, weight =
tokens `t_i`). A practical approximation is **greedy by value density**:

$$\text{rank}_i = \frac{v_i}{t_i}, \quad \text{take files by decreasing rank while } \sum t_i \le T_{max}.$$

`v_i` is the existing importance (`16_key_files`, health), `t_i` the §E.1 estimate. Greedy
density gives a good approximation and explainability ("why this file was included").

## E.6 Performance (complexity)

| Step | Complexity | Bottleneck | Rust gain |
|---|---|---|---|
| Tree walk | `O(N)` files | system calls | `ignore` + parallelism |
| Snapshot hashing | `O(B)` bytes | I/O + CPU | `rayon`, streaming `sha2` |
| Secret scan | `O(L)` lines × #patterns | regexes | `aho-corasick` prefilter, `regex` |
| Text dump | `O(B)` | I/O | buffering |
| Archiving | `O(B)` | compression | parallel parts |

Realistically 3–6× faster on 8 cores for mixed I/O-CPU load.

## E.7 Health score (proposed model)

`22_project_health_report` scores five categories. A **transparent** weighted mean, each
sub-score in `[0..100]`:

$$\text{Health} = \sum_{c} w_c \cdot S_c, \quad \sum_c w_c = 1,$$

for example `w = {architecture .25, security .25, maintainability .20, documentation .15,
AI readiness .15}`. Each `S_c` is a deterministic function of measurable metrics (share of
files >500 lines, critical findings, README/tests/CI present, …). Every point must be
**reproducible and explainable**.

---

# PART F. NON-FUNCTIONAL REQUIREMENTS

| Category | Requirement |
|---|---|
| Privacy | All analysis local; network only on an explicit action (§B.8); OS secrets in a secure store |
| Security | Source immutable; path-traversal-safe extraction; symlinks never followed |
| Performance | Parallel walk/hash; streaming of large files; responsive UI (background work) |
| Reliability | One report failing does not fail the export; cancellation at any time; transactional DB |
| Cross-platform | One codebase for Win/macOS/Linux; platform paths/tray/autostart behind abstractions |
| Accessibility | UI zoom, themes, readable contrast, keyboard navigation |
| Internationalization | RU/EN interface and (new) artifacts; extensible |
| Testability | Core without UI; detector corpus; full-export smoke test |
| Updatability | Model limits and secret signatures in updatable data, not code |

---

# PART G. MIGRATION PLAN (Python → Rust + Tauri)

Step by step, keeping a working product and **feature parity**:

1. **Freeze contracts.** Capture artifact formats (§D.5) as golden references from the
   Python version.
2. **Rust core skeleton.** Cargo workspace, `engine` + empty sub-crates; shared
   progress/log/cancellation types.
3. **Port the core bottom-up:** `scanner` → `ignore/policy` → `security` → `diff` →
   `archive` → `reports`, comparing each against the references.
4. **Storage on SQLite** (§D) + legacy JSON history import.
5. **CLI binary** over `engine` (§B.5) — before the GUI, so the core is tested on real
   projects without an interface.
6. **Tauri shell + frontend** — pages, preview, dashboard, progress events.
7. **New features** (§B.1 signatures + entropy, §B.2 tokens, §B.3 fit-to-budget, §B.9
   human reports).
8. **Packaging** with the tauri bundler (msi/nsis, dmg + notarisation, AppImage/deb) +
   code signing.
9. **Parity and switch-over.** When CLI + GUI give the same (or better) result, the Rust
   version becomes primary.

**Test strategy:** golden artifact references (determinism), property tests for
ignore/diff, detector corpus tests (precision/recall), an integration smoke export over
demo projects of several stacks, cross-platform CI (Win/macOS/Linux).

---

## Appendix 1. Feature → legacy module → target

| Capability | Legacy (module) | Target (crate) | Status |
|---|---|---|---|
| Export orchestration | `services/exporter.py` | `engine` | port |
| Safe modes | `export_policy.py` | `security::policy` | port |
| Secret redaction | `text_utils`, `insights/security.py` | `security` | port → **strengthen (B.1)** |
| Stack detection | `stack_detector.py` | `scanner::stack` | port |
| `.exportignore`/rules | `export_ignore.py` | `scanner::ignore` | port |
| Diff/incremental | `diff_service.py`, `incremental.py` | `diff` (git2) | port |
| Archive/split/restore | `archive_service.py` | `archive` | port |
| ~30 insight reports | `reports/insights/*` | `reports` | port |
| History/snapshots | `export_history.py` (JSON) | `storage` (SQLite) | port → **DB (D)** |
| Tokens (+bytes) | `token_counter.py` | `tokens` | port → **refine (B.2)** |
| Fit to budget | — | `tokens` + `engine` | **new (B.3)** |
| CLI/headless | — | binary over `engine` | **new (B.5)** |
| Human reports/PDF | partial (HTML dashboard) | `reports` | **new (B.9)** |
| AI integration | clipboard | `engine` + FE | **new (B.8)** |
| Cross-platform | no (Windows) | Tauri | **new (B.4)** |
| GUI | PySide6 | Tauri + webview | replace |

## Appendix 2. External format contracts

`PROJECT_PROFILE.json` · `manifest.json` · `INDEX.md` · `06_security_scan.json` ·
`06_security_scan.sarif` (SARIF 2.1.0) · `ARCHIVE_SET_MANIFEST.json` ·
`RESTORE_INSTRUCTIONS.md` · `restore_archives.py` · `28_export_plan.json` ·
`14_dependency_graph.mmd` (Mermaid) · `REPORT_DASHBOARD.html` · `REPORT_PLUGINS.json`.

## Appendix 3. Recommended Rust crates

`tauri`, `serde`/`serde_json`, `ignore`, `walkdir`, `globset`, `regex`, `aho-corasick`,
`git2`, `sha2`, `zip`, `flate2`, `rayon`, `crossbeam-channel`, `rusqlite`/`sqlx`,
`keyring`, `tera`/`askama`, `tiktoken-rs` (optional), `fluent` (optional). Settings/log
paths (§D.4) are resolved by hand, without `directories`/`dirs` (MPL-2.0 dependency,
decision 2026-07-22).

## Appendix 4. Capabilities added after the original specification

Owner-directed additions that go beyond Parts A–B. Each is recorded with its reasoning in
`open-questions.md`; behaviour is described in `docs/architecture/overview.md`.

| Capability | Decision |
|---|---|
| Sterile copy (`codepack sanitize`): comments stripped by tree-sitter, `PATH` formatters | 2026-07-28 |
| Archive format choice: ZIP default, 7z, RAR through RARLAB's own tool | Q32, Q54 |
| Single-file export (`codepack onefile`): whole readable source in one Markdown/TXT file | Q55 |
| Default save location: the user's Desktop | Q56 |
| Module system in the desktop app: module 1 "Pack", module 2 "System" (processes, ports) | Q57 |

---

*End of blueprint. Keep §D.5 formats backward compatible; update Appendix 4 when the
owner adds a capability the specification did not foresee.*
