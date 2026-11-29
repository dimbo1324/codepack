# Architecture: what exists today

> What is **actually in the code**, not what is planned. Updated whenever the shape of the
> system changes: a new crate, a new layer, a new operational job. The engineering history
> is in the git log.

**Last revised:** 2026-11-29 · **Version:** 2.2.0
**Platforms:** Windows 10/11, macOS and Linux — the quality gate runs on all three.
`cargo xtask package` produces an NSIS installer on Windows and `.deb`/`.rpm`/`.AppImage`
on Linux, each with a `SHA256SUMS.txt`. Linux packages are installed and run in clean
`ubuntu:24.04`, `debian:12` and `fedora:41` containers before they ship. There is no
macOS bundle, and nothing is code-signed yet.

## The shape of the system

```text
codepack-core            domain types, config, paths, cancellation, time, classification
   ↑
codepack-scanner  codepack-security  codepack-diff  codepack-storage  codepack-tokens
codepack-reports  codepack-archive   codepack-sanitize
   ↑
codepack-engine          the eight-step export pipeline, and the single-file export
   ↑                ↑
codepack-cli      apps/desktop (Tauri + React)  ──→  codepack-system (processes, ports)
   ↑        ↖      ↗
codepack mcp   codepack-ai, codepack-ai-api (stage S13)
```

Dependencies point strictly downward with no cycles. The two front ends sit **side by
side** over the engine — the desktop app calls `codepack-engine` directly and never
shells out to the CLI. The MCP server is a third *surface*, not a third front end: it
lives inside `codepack-cli` and calls that binary's own command builders, so an agent and
a person cannot get different answers about the same project. No `codepack-*` crate knows
about Tauri or the frontend (invariant I8), so the core builds and tests headless.

## The crates

| Crate | What it does |
|---|---|
| `codepack-core` | `Config` and its normalization, legacy settings migration, the six AI presets, `AppPaths`, `desktop_dir` (the default save location), `CancellationToken`, progress and log events, `safe_join`, text/binary classification, the civil-date algorithm, the `.codepack-allow` format. |
| `codepack-scanner` | Walks the tree, applies ignore rules (base list, per-stack, `.exportignore`, user rules), detects the stack, builds the export plan. Symlinks are never followed (I7). |
| `codepack-security` | Safe-export modes, secret redaction (plain or with stable per-secret labels), and the detector: provider signatures, entropy, a keyword cascade, URL and HTTP-auth credentials, risky-code shapes. An accuracy corpus test whose thresholds may never be lowered (I9). Emits SARIF 2.1.0. |
| `codepack-diff` | Differential export and snapshots through `git2`; never needs a `git` binary. |
| `codepack-storage` | SQLite: seven tables plus `schema_version`, numbered migrations, history, snapshots, findings, per-project retention. `journal_mode()` makes a WAL fallback observable (`codepack doctor`). |
| `codepack-tokens` | Byte formatting preserved verbatim from the previous version (I4), token estimates, budget selection, and `ModelContextLimits`, which `--budget <model>` resolves through. |
| `codepack-reports` | About thirty insight reports, `PROJECT_PROFILE.json`, `AI_CONTEXT/`, `AI_PROMPTS/`, the HTML dashboard, and the human-oriented project overview, onboarding guide and review checklist. |
| `codepack-archive` | Archive building and restore. ZIP by default; 7z on request; RAR written by RARLAB's own `rar`/`Rar.exe` when it is installed. Splitting, set manifests, path-traversal-safe extraction bounded in size, depth and member count (I7). 7z and RAR bundles are write-only: `ArchiveFormat::ensure_reopenable` refuses to reopen them with a reason. |
| `codepack-sanitize` | The sterile copy: comments stripped by tree-sitter parsers, code reformatted by a formatter found on `PATH`. Reuses the scanner's selection and the security crate's filter and redaction — never a second, less guarded path out. |
| `codepack-engine` | The pipeline: plan → copy → structure → git → text dump → analytics → manifest → archive, cancellation checked inside each step's loops. `single_file` writes a whole project's readable source into one Markdown or text file. The activity log (`LogSink`, `LogLine`). |
| `codepack-system` | Read-only lists of running processes and occupied ports (TCP/UDP, IPv4/IPv6, state, owning PID and process), read directly from OS interfaces: `/proc` on Linux, Win32 ToolHelp and IP Helper (`windows-sys`) on Windows, libproc on macOS. The one crate permitted `unsafe`, confined to its FFI modules with a `SAFETY` comment on every block. It lists sockets and never opens one. |
| `codepack-ai` | Stage S13's offline half: a briefing file and a command for a coding agent already on the machine. No transport. |
| `codepack-ai-api` | Stage S13's API path: `ask`, the OS credential store, the Anthropic client behind the `AiProvider` trait, TLS through `rustls` with roots from the OS store. **The only crate allowed to reach the network** (I1). |
| `xtask` | Task runner and quality gate. |

## The front ends

**`codepack-cli`** — the `codepack` binary: `export`, `preview`, `scan`, `verify`,
`explain`, `onefile`, `sanitize`, `handoff`, `ask`, `key set|status|clear`, `init --hook`,
`settings export|import`, `history`, `doctor`, `completions`, and `mcp`. Published
contracts, each in its own module with its own tests:

- **Exit codes** `0` success, `1` error, `2` bad arguments, `3` critical secrets found. A
  real failure always outranks "secrets found".
- **`--json`** carries `schema_version` and a `command` discriminator with a flattened
  payload. Machine output is the only thing on stdout; progress and errors go to stderr.
- **Configuration** resolves defaults → global settings → `.codepack.toml` → flags, the
  narrower scope winning; a preset applies just before the flags. An unknown key in
  `.codepack.toml` is an error.

`scan` forces safe mode to `full` (it answers "are there secrets in this project", not "is
my bundle clean"), reads the working tree, the index (`--staged`) or the history
(`--history`), writes SARIF (`--sarif`) and gates on `--fail-on <severity>` (default
`critical`). An export or single-file output inside the project is refused (I2); with no
`--out`, `onefile` writes to the user's Desktop and `export` to the project's parent
folder.

**`codepack mcp`** — the Model Context Protocol over stdin/stdout (JSON-RPC 2.0, one
message per line) with four tools: `codepack_preview`, `codepack_scan`, `codepack_explain`,
`codepack_export`. stdio only; a failed tool answers with `isError` inside a successful
result so the model can read the reason.

**`apps/desktop`** — the Tauri shell (`codepack-desktop`) and a React 19 + TypeScript +
Vite + Tailwind CSS v4 frontend with zustand state and a vitest suite that `cargo xtask
gate` runs. The app is a set of **modules** chosen from a switcher in the top bar; each
module is a horizontal workspace of cards:

- **Module 1 "Pack"** — the export product: project, settings, security, preview tree
  with manual overrides, progress log, result (handoff, ask, bundle reports), history,
  analytics, sterile copy.
- **Module 2 "System"** — read-only lists of running processes and occupied ports from
  `codepack-system`.

Dark and light monochrome themes, the palette shifting slightly per module. The window
fits the monitor it opens on and derives an interface scale from the work area until the
user picks one (`Ctrl +`/`-`/`0`, `Ctrl`+wheel, status bar). The default save folder is
the Desktop from the OS known-folder lookup, falling back to `desktop_dir`. The webview
holds **no filesystem permission** (`capabilities/default.json`): every file operation is a
`#[tauri::command]` reached through one typed client module, and the content security
policy admits no remote source. Exports run on a background thread with a run id and can
be cancelled. S13's ask card refuses a bundle with critical findings unless overridden;
the API key crosses the IPC boundary inbound only.

## Supporting parts

| Part | State |
|---|---|
| Quality gate (`cargo xtask gate`) | Format, clippy with warnings denied, tests, `cargo deny`, ignored-advisory review, frontend format/typecheck/lint/tests, the `scripts/` suite, agent-rule sync, report redaction, network isolation, installer artifact. Runs every section and reports all of them; writes `target/gate-logs/<timestamp>/` (summary, per-command logs, JUnit XML) and a `latest/` copy, keeping 20 runs. |
| Network isolation | A gate step enforcing I1: only `codepack-ai-api` may declare an HTTP client, and only `codepack-cli` and `codepack-desktop` may depend on it. |
| Report redaction | A gate step: raw file content is reachable only through `text::read_text_unredacted`, and every caller is declared with a reason in `crates/xtask/src/report_redaction.rs`. |
| Golden parity (`tests/golden/`) | References produced by running the archived previous implementation on three fixtures; regenerated by `cargo xtask golden`, never edited to pass. |
| Machine paths in artifacts | `Config::disclose_absolute_paths`, off by default: artifacts carry the project's name instead of absolute paths. |
| Activity log | A daily-rotating, redacted log (`LogLine` can only be built through the redactor) plus a separate `codepack-panics.log`; `codepack doctor --collect-logs DIR` copies it out with the home directory replaced by `<home>`. |
| Extracted-bundle cache (desktop) | Under `AppPaths::data_dir()`, swept at startup by age (14 days) and total size (1024 MB). |
| Packaging | `cargo xtask package`. Windows: NSIS, per-user install without elevation, a consent page the computer's owner must accept before installing, version metadata, `setup.exe`/`SETUP.txt` duplicated at the repository root and checked by the gate. Linux: `.deb`/`.rpm` (also carrying `/usr/bin/codepack`, its man page and bash/zsh/fish completions, the CLI cross-built in `debian:12`) and `.AppImage`. No executable packers; checksums beside every bundle. Brand icons in light and dark variants under `assets/brand/`. |
| Releases | `release.yml` publishes a GitHub Release on a `v*` tag and attests every file with `actions/attest-build-provenance`. |
| CI | `ci.yml`: the gate on `ubuntu-latest`, `macos-latest` and `windows-latest` independently, with annotations naming each failing section and test; every action pinned by commit SHA, `persist-credentials: false`, `contents: read`. `package-linux.yml` (path-filtered) builds and installs the Linux packages. `perf-smoke-weekly.yml` runs the ignored 5k-vs-50k-file scaling test with a per-step breakdown, a 300 MiB scan test and the archive mid-file cancellation test. |
| Project config (`.codepack.toml`) | TOML at the project root, all fields optional, overriding global settings. |
| GitHub Action (`action.yml`) | A composite action running `scan` and emitting SARIF; builds from source. |
| Dev scripts (`dev_tools_scripts_runner.py`, `scripts/`) | The cross-platform door to routine jobs: quality gate, formatting, dev run, installer, doctor, hooks, clean, selftest. |

## Known debt

- **No complete exchange with a provider has been made.** S13's API path is tested end to
  end and a real TLS handshake with the endpoint is proven, but a question-and-answer
  round trip needs a real key, which no session building it had.
- **A send cannot be cancelled** — `ureq` has no handle to interrupt a request in flight.
- **The MCP server** handles one request at a time and ignores cancellation.
- **7z and RAR bundles cannot be reopened** by `verify`, `handoff`, MCP or the desktop.
- **RAR needs RARLAB's tool installed**; without it RAR output is refused with install
  instructions.
- Artifact localization is a pilot (one report and the text-dump header); the rest is English.
- Redaction labels reach the text dump and git reports, not scan artifacts (an I5 change).
- A history scan stops at 500 commits and 8 MB per file version unless told otherwise;
  both limits are reported.
- Archive splitting uses First-Fit, not First-Fit Decreasing.
- On a line without a keyword, a provider signature and the entropy detector can both report.
- A short word-like password is indistinguishable by shape from a host name outside a URL.
- `codepack-reports` checks cancellation between reports, not inside each report.
- Cancelling while one very large file is being packed into the export's archive
  (`build_final_archives`) waits for that file; the sterile copy's packer (`pack_files`)
  is interruptible inside a file (`tests/cancellation_mid_file.rs`).
- The `codepack-desktop` binary in the Linux packages is built on `ubuntu-latest` and
  likely needs a newer glibc than Debian 12 has; the CLI is cross-built and does not.
- The desktop opens a fresh SQLite connection per history command rather than sharing one;
  there is no two-process WAL contention test.
- The copy step is sequential; whether parallelizing it pays off awaits the weekly
  performance numbers.
- Paths containing non-UTF-8 bytes or a literal backslash are excluded with a reason on
  Linux/macOS rather than exported.

## What came before

Project Exporter Desktop 1.0.1: Python 3.11+, PySide6, about 13,400 lines, Windows only,
PyInstaller and Inno Setup. It is preserved as an archive and remains the behavioural
reference for constants and artifact formats. It was rewritten for cross-platform reach,
performance without the GIL, static typing, SQLite storage, and a stronger secret detector.
