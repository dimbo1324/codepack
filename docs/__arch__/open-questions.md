# Owner decisions and open questions

> The log of decisions that constrain the project's future. A decision made in chat and
> not written here does not exist: the next session will not know about it.
>
> Translated to English and condensed on 2026-11-28 (Q52). Each entry keeps the decision
> and its reasoning; the full debate behind an entry is in the git history of this file.
> Question IDs (`Q1`…) are stable and referenced from code — never renumber them.

**Contents:** [Decisions](#decisions) (chronological) · [Questions](#questions) (by ID).

---

## Decisions

### 2026-07-22 — Rewrite on Rust + Tauri

The Python + PySide6 implementation is replaced by Rust (core) + Tauri (desktop) +
TypeScript (UI), for cross-platform reach, performance without the GIL, static typing and
a smaller distribution. The old code is preserved in `docs/__arch__/codepack-main.zip` as
the behavioural reference; feature parity comes before anything new (`ROADMAP.md` §5).

### 2026-07-22 — Bytes stay, tokens are added

Byte sizes stay wherever they were; token estimates are added **beside** them. Invariant
I4; stage S6 reproduces byte values exactly, under a regression test.

### 2026-07-22 — Results are for people, not only for AI

Two audiences: AI assistants and people from senior developers to non-technical
stakeholders. Stage S12 exists because of this.

### 2026-07-22 — Development by AI agents

About 90% of tasks are done by AI agents; the rule infrastructure (`.ai/`, `.claude/`,
`.codex/`) is part of the product's development, with a mandatory orientation ritual and
a gate-checked, generated `AGENTS.md`.

### 2026-07-22 — Documentation language *(superseded)*

Originally all documentation, rule modules and agent reports were Russian. Rule modules
switched to English the same day (`.ai/CHANGELOG.md`); internal documents switched to
English on 2026-11-28 (Q52). Owner reports in chat remain Russian.

### 2026-07-22 — Settings paths resolved by hand, without `directories`

`codepack-core::paths` resolves settings/log locations (BLUEPRINT §D.4) from environment
variables. `directories` pulls `option-ext` (MPL-2.0); the owner chose to avoid the
dependency rather than allow a copyleft licence. `layout()` is a pure function tested for
all three OSes on any host.

### 2026-07-23 — `cargo-deny` allows wildcard versions for workspace path dependencies

`deny.toml` sets `[bans] allow-wildcard-paths = true`. A path dependency is pinned by the
working tree itself; the wildcard check targets crates.io dependencies, which stay denied.

### 2026-07-23 — `*.egg-info` really matches as a glob

The Python stack's `*.egg-info` entry is matched as a glob. In legacy it was compared as an
exact name and never fired; reproducing the intended meaning is a deliberate deviation,
and a golden divergence on such a directory is expected.

### 2026-07-25 — Golden parity is proven by running the legacy

Parity is confirmed by **executing** the old program and comparing its real output, not by
reading its source: all machine-readable artifacts plus the full list of archive member
names; Markdown/txt reports by presence only; timestamps and absolute paths normalized.
References are committed; `cargo xtask golden` regenerates them (Python on the developer
machine only); CI never runs the legacy.

### 2026-07-25 — `28_export_plan.json` restores two missing fields

`PlanSummary` regains `estimated_included_size` and `skipped_dirs_count`. Their absence
had been justified by a byte formatter that did not exist yet; S6 shipped it, so the
reason expired. Restoring a contract is not a change: no `schema_version` bump.

### 2026-07-25 — Product name `codepack` (closes Q5)

Final. The name is in every crate, CI, document and the remote; "Desktop" contradicts a CLI
and cross-platform reach.

### 2026-07-25 — Core crates are not published (Q3)

`codepack-*` crates stay internal; publishing would freeze an API that is still moving.
The `cargo publish` deny in `.claude/settings.json` stays.

### 2026-07-25 — Monetization is not decided at the core stage (Q4)

No feature is marked paid and no tiers are designed in; revisit at S12 (raised there, still
undecided).

### 2026-07-25 — Core hardening scope before S10

Before S10: wire the token capabilities, move duplicated classification constants to core
(Q7), retention and history import (Q10), export profiles (Q8), real `base..target` diff
(Q9), model-limits file (Q11), the AWS-secret signature (Q15), a real `redacted_count`.
Deliberately not now: in-report cancellation (Q13), First-Fit Decreasing (Q14), full
artifact localization (Q12).

### 2026-07-25 — Decisions after the hardening pass

- **Q16:** fix the I3 leak with a narrow prefix check rather than abandoning legacy
  redaction; I3 stays absolute.
- **Q7 and Q15:** a separate task before S10.
- **Q13:** closed as an accepted deviation — pipeline-level cancellation is enough.
- **Q12, Q14:** stay deferred.

### 2026-07-25 — `.codepack.toml`: an unknown key is an error

Parsed with `deny_unknown_fields`. A silently ignored `safe_moed = "safe"` would make a team
believe it exports safely when it does not. A file written for a newer version may not
load in an older one; acceptable, since the file lives beside the code that defines its
version.

### 2026-07-25 — `scan` looks wider than export

`codepack scan` forces safe mode to `full`: scanning only what an export would include
always answers "clean", because safe mode already removed the dangerous files. Exit code 3
from `scan` means "the project contains critical secrets", not "the bundle is unsafe".
Ignore rules still apply.

### 2026-07-25 — S12 results

S12 is partial; Mermaid rendering/diagram export (Q19) and `file:line` links (Q20) are
recorded as questions. Q4 and Q12 unchanged; the three new S12 reports are English like the
rest of the non-pilot catalogue.

### 2026-07-25 — `cargo-deny`: accepted unmaintained advisories and licence exceptions

After S11 added the tray and watch mode, `cargo deny check` failed. The owner approved
targeted exceptions in `deny.toml`: 16 RUSTSEC "unmaintained" advisories, all transitive
(5 `unic-*` via `urlpattern → tauri-utils`; 10 GTK3 binding crates via
`tray-icon`/`muda`; `proc-macro-error` via `glib-macros`), none with a safe upgrade; and
licence exceptions for 6 transitive crates (`cssparser`, `cssparser-macros`,
`dtoa-short`, `option-ext`, `selectors` — MPL-2.0 via `wry`; `notify` — CC0-1.0). Revisit
if Tauri moves the tray to GTK4 or `urlpattern` drops `unic-*`. The reasons were later
rewritten for Linux reality (audit 2026-09-07, S-3).

### 2026-07-26 — Build scope narrowed to Windows 10/11 *(superseded 2026-09-06)*

CI, build and installer for Windows only; cross-platform code commented out with
`TODO(cross-platform)` rather than deleted, so returning was a day's work. Reversed on
2026-09-06.

### 2026-07-26 — Windows installer pulled forward from S14

An NSIS `.exe` now, out of stage order; signing, notarisation and auto-update stay in S14.
`installMode = currentUser`: no administrator rights. Unsigned, so SmartScreen warns.

### 2026-07-26 — Automatic formatting is mandatory

`rustfmt` for Rust, Prettier for the frontend and markup; `cargo xtask fmt` runs both; a
tracked `.githooks/pre-commit` formats only staged files; frontend format checks are in the
gate. The one-off whole-tree reformat was its own commit.

### 2026-07-26 — Constant sets extended for systems code

The owner asked for OS-level sources (`torvalds/linux`). Legacy sets were **not edited**;
additions live in separate named lists (`SYSTEMS_TEXT_EXTENSIONS`,
`SYSTEMS_TEXT_FILENAMES`, `SYSTEMS_LANGUAGE_BY_EXTENSION`, `LANGUAGE_BY_FILENAME`) merged at
lookup, so "133/84/15 entries from the archive" stays literally true. Assembly, device
trees, linker scripts, `Makefile`, `Kconfig` are now text with languages; five new stacks.
Verified on a real 7,362-file kernel slice.

### 2026-07-26 — The installer registers as an ordinary Windows program

Bundle metadata (`publisher`, `copyright`, `category`, `homepage`, descriptions) and a Start
menu folder, so the app appears under Installed apps. Verified by a real silent install and
uninstall (HKCU uninstall key, shortcuts, clean removal).

### 2026-07-26 — `IgnoredDirMatcher` understands root-relative paths (closes Q23)

An entry without a separator matches a name at any depth; an entry with a slash matches
exactly one root-relative place. The Linux-kernel rule regained its build-output entries.
Side effect: Ruby's `vendor/bundle`, dead in legacy, now works — a deliberate, expected
divergence.

### 2026-07-27 — Hand-written frontend design system *(superseded 2026-11-28 by Q57)*

The Svelte UI used its own CSS variables and components, no CSS framework: the CSP admits
no remote sources, the dependency rule forbids a heavy library for a small need, and the
theme was written framework-free from S11. The React rewrite adopted Tailwind CSS v4 by
owner decision.

### 2026-07-27 — Drag-and-drop does not widen the webview's permissions

A folder can be dropped onto the window; the webview receives only a path string, exactly
what the folder dialog already gives, and the path goes back to Rust. No capability
changed. With several paths, the first is taken.

### 2026-07-27 — Script output degrades to ASCII; the console code page is left alone

`scripts/_toolkit/terminal.py` replaces unencodable characters with ASCII equivalents (`—`
→ `--`) instead of crashing on cp866; `SetConsoleOutputCP(65001)` was rejected because it
outlives the process. Text that must be exact (paths, commands) is written in ASCII.

### 2026-07-27 — `clean-project` refuses paths that do not decode

The deletion planner reads `git status` as bytes and decodes strictly; any non-UTF-8 path
refuses the whole plan. A replacement-character name would not match the protection rules
while `rmtree` would get the real one — fail closed.

### 2026-07-27 — S13 in two forms; Anthropic first, behind a trait (partly answers Q2)

API integration (key in the OS store, answer in the app) **and** an offline handoff to
local agents (Claude Code, Codex read the filesystem; sending them a bundle over HTTP is
pointless). Anthropic is the only provider, behind a vendor-neutral `AiProvider`. One
question, one answer, appended to `AI_ANSWER.md`; a summary and explicit confirmation
before sending.

### 2026-07-27 — A bundle with critical findings is refused by default

`SendPlan::check` refuses on critical findings; only an explicit, separate override
bypasses it. Missing scan results are a warning, not a refusal, but `None` ("not scanned")
is never collapsed into `Some(0)` ("clean"). The check runs before the key is read.

### 2026-07-27 — Platform TLS instead of rustls *(superseded 2026-09-13)*

`ureq` with `native-tls-no-default` (SChannel on Windows): corporate proxies keep their CA
in the OS store, and every rustls route pulled the Mozilla root list under
CDLA-Permissive-2.0, outside the licence policy. The chosen feature turned out to select
no TLS provider at all; see 2026-09-13.

### 2026-07-27 — Audit 2026-07-27: content redaction widened, structural detectors (closes Q18)

The text dump leaked secrets the scanner itself called critical, because content
redaction used only the narrow legacy keyword list. `redact::find_redaction_spans` now
uses the scanner's wider keywords, provider signatures, Telegram, URL passwords and HTTP
authorization — **not** entropy (too many false positives for silently rewriting
content). New `patterns::credentials` finds a URL password by **position** (between the
first `:` after `://` and an `@` before the first `/`/`?`/`#`/space) and `Basic`/`Bearer`
tokens. Legacy constant sets untouched; corpus precision 1.000, recall up; golden 3/3.

### 2026-07-27 — Audit 2026-07-27: findings 3–7

Poisoned mutexes in desktop state recover via `unwrap_or_else(into_inner)`, proven by a
test; `watch_clipboard_auto_update` implemented instead of removed; an unused clipboard
plugin removed; three files over 600 lines split; `AGENTS.md` trimmed to 29.0 KiB by
removing duplicated paragraphs. Finding 8 (S13 not wired) was unfinished work, not a defect.

### 2026-07-28 — Sterile copy (`codepack-sanitize`), out of stage order

A standalone action building a separate folder with comments stripped by **tree-sitter**
parsers (never regex) and code reformatted by a formatter found on the user's `PATH` (none
vendored), covering every detected stack with an honest list of what is not covered. It
**must** reuse `codepack-security`'s redaction and safety filter — never a second, less
guarded path out. New crate, CLI subcommand, Tauri command and page; artifact
`STERILE_COPY_REPORT.md/.json` with its own `schema_version`. Open details: Q24.

### 2026-08-05 — A date is never taken or shown without its time

Every dated fact is read and reported with hours, minutes, seconds and zone — for agents
and for the product. New rule module `09-time-and-timestamps.md`; `codepack-core::time`
no longer offers a date-only formatter; the git sections of `04_git_report.txt`,
`05_git_deep.txt` and `21_git_timeline_report.md` stamp each commit to the second
(committer date); desktop history shows the exact moment. No I5 bump: no contract artifact
changed. A deliberate deviation from legacy's `--date=short`.

### 2026-08-06 — Four capabilities in one task

- `codepack-ai` was split by an `api` feature so neither binary linked a transport
  *(superseded: the API half became `codepack-ai-api`, see Q41 and 2026-09-12)*.
- Redaction labels are **numbered, not hashed**: a truncated hash beside a secret is a
  verifiable commitment to it, which weakens I3. Labels are per bundle and order-dependent.
- `redaction_labels` is off by default, so every artifact is byte-identical when off; scope
  is the text dump and the git reports (widening to scan artifacts is Q34).
- Q25 closed with `--fail-on <severity>`, default `critical`.
- The hook does not block a commit when `codepack` is missing; it warns loudly (Q35).
- History-scan limits are visible in the report (Q36).

### 2026-08-06 — Paths are never compared as strings

CI failed twice on the same shape: a test compared a `git2` workdir path with a `tempfile`
path, and the Windows runner's `TEMP` is an 8.3 short name. Rule: compare canonicalized
paths on both sides, or compare what is really being checked.

### 2026-08-06 — MCP server: a third surface, not a third front end

`codepack mcp` lives inside `codepack-cli` and calls the same builder functions, because
`preview`/`scan`/`explain` are CLI decisions (configuration layers, forced `full` scan,
budget, report shapes). stdio only — I1 unaffected. A failed tool returns `isError: true`
inside a successful result so the model can read it; protocol faults stay JSON-RPC errors.
Not done: cancellation (Q37), MCP resources and prompts, handoff as a tool. Protocol
version fixed at `2025-06-18` (Q38).

### 2026-09-06 — The README promised more than the code: redaction and the archive

`README.md` said secrets never reach the archive. Copied files are byte-for-byte copies:
what keeps a credential out is the **selection** (safe mode), not content redaction, whose
real application points are the text dump and the sterile copy. Text corrected; behaviour
unchanged (Q39).

### 2026-09-06 — Cross-platform returns, and three audit decisions

The owner wants the program to run on many machines, including the team's. The 2026-07-26
Windows-only narrowing is reversed (Q21 diagnosed first). Q41: the API half of
`codepack-ai` moves out of the workspace (it compiled `keyring`/`ureq` everywhere for
unreachable code). Q40: `disclose_absolute_paths` defaults to off. Q42: settings
export/import is wired in. Q39 stays closed: copied content is not redacted.

### 2026-09-06 — Q21 closed

The only failing Unix test fed `safe_join` a `C:\Users\…` path: a backslash is a separator
only on Windows. `safe_join` now refuses any segment containing a backslash on every
platform. Three more defects surfaced once `--no-fail-fast` named every failure (formatter
lookup never tried the bare name on Unix; `05_git_deep.txt` printed an absolute path past
Q40; the bundle-wide path check searched two spellings instead of three). The gate now
annotates the failing section and each failing test, because a step's log needs admin
rights and an annotation does not.

### 2026-09-06 — Release 2.0.0

The first release of the Rust rewrite; `2.0.0-dev` → `2.0.0`. Not included, by name: code
signing and notarisation (needs a certificate), macOS and Linux installers (Linux followed
the same day), auto-update (Q1), the S13 API path, Q19/Q20/Q43. Gate green on three OSes,
1,553 tests, plus a ~50k-file perf run.

### 2026-09-06 — The performance test checks scaling, not one wall-clock number

*An assistant decision the owner may reverse.* The ignored 50k-file test failed at 317.7 s
against a 300 s ceiling set on a faster machine; run-to-run noise was 27%. The test now
measures 5k and 50k files in one run and asserts the ratio `< 20×` (observed 11.3×,
linear plus a constant), which catches a quadratic blow-up on any hardware; the absolute
ceiling stays as a backstop at 600 s (2× the measurement, the original rule). To reverse:
set the budget back to 300 s and keep the test red until a performance pass.

### 2026-09-06 — Two races on first database open

`migrate` read the schema version outside a write lock (rusqlite transactions are
DEFERRED), so two first openers both ran `CREATE TABLE`: now `TransactionBehavior::Immediate`
with a re-read inside. `PRAGMA journal_mode = WAL` bypasses the busy handler: now retried
until the file reports `wal`, with `busy_timeout` set first. Covered by an eight-thread
barrier test run twenty times.

### 2026-09-06 — Linux packages, Unix modes, XDG database

`bundle.targets = [nsis, deb, rpm, appimage]` with per-distribution dependencies; a CI job
inspects the built `.deb`. `copy::preserve_mode` keeps the source mode plus `0o600`;
extraction masks setuid/setgid/sticky. The Linux database moved from `$XDG_CONFIG_HOME` to
`$XDG_DATA_HOME/codepack`, migrated with its `-wal`/`-shm`, never losing history on failure.

### 2026-09-12 — S13 finished: the API path gets a command and a screen, I1 regains its exception

The owner chose "in the release build": `codepack-ai-api` returns to the workspace and both
front ends depend on it (rejected: an off-by-default cargo feature; a separate
`codepack-ask` binary). `keyring` 4.2's Linux backend is pure Rust over D-Bus — no new
system packages. The `network isolation` gate enforces two rules: only `codepack-ai-api`
may declare an HTTP client, and only `codepack-cli` and `codepack-desktop` may depend on it
— keeping any transport above the engine. The key is read from stdin only, terminal echo
is not hidden (that would need `unsafe` FFI or a crate) and the prompt says so; there is no
`key show`. Removed with the exclusion: `cargo xtask ai-api`, `ai-api-weekly.yml`, the
`format (ai-api)` gate section, the version-drift test. Not done: a live provider exchange;
cancelling a send.

### 2026-09-13 — Release 2.1.0

The tree carried two additions under the released 2.0.1 number (S13's API path, window
zoom); building `setup.exe` from it would repeat the "number describes one binary, bytes
another" defect. The owner chose 2.1.0 with a `v*` tag so `release.yml` publishes a public
GitHub Release. All branches except `main` deleted after fast-forward merges.

### 2026-09-13 — S13 could never have worked; rustls with OS roots

`ureq` 3 picks its TLS provider by `cfg(feature = "native-tls")`; `native-tls-no-default`
adds the dependency without the feature, so **every HTTPS request panicked** since
2026-07-27. Owner decision: `rustls` with roots loaded from the OS store via
`rustls-native-certs` (Apache-2.0/ISC/MIT) as `RootCerts::Specific`.
`rustls-platform-verifier` was rejected: it pulls `webpki-root-certs` (CDLA). Uses `ureq`'s
private `_ring` feature, guarded by a real-handshake test (run weekly, not in the gate).
OpenSSL left the graph on every target. `package-linux.yml`'s path filter now includes
manifests and the lock file.

### 2026-11-28 — All documentation in English; redundant documents removed (Q52)

Owner instruction: "Remove redundant documentation. Make all documentation current for
the project. All documentation must be in English." Internal documents translated and
condensed in place (file names, section numbers and question IDs kept); the closed
2026-09-07 audit text deleted, its open items recorded as Q58–Q60. The internal/external
audience split stays.

### 2026-11-28 — `codepack-system` may use `unsafe` (Q53)

The owner chose to build the System module directly over Rust's low-level OS interfaces.
`codepack-system` is the one approved exception to the no-`unsafe` rule: FFI modules only,
each `unsafe` block with a `// SAFETY:` comment.

### 2026-11-28 — Release 2.2.0 contents

Single-file export (Q55), Desktop as the default save location (Q56), RAR through RARLAB's
tool (Q54), the module system with the React frontend and module 2 "System" (Q57), the
installer consent page, new icons, and a CI fix: the weekly `perf_smoke` test dropped its
own output `TempDir` before checking it.

---

## Questions

Status values: **open**, **decided**, **partly decided**, **deferred**, **superseded**.
"Owner" decides every question unless stated otherwise.

### Q1 — Auto-update (S14)?
**Open** (2026-07-22). Not designed; nothing in the product checks for updates.

### Q2 — Which models and providers in S13?
**Partly decided** (2026-07-27). Anthropic only, behind `AiProvider`; models
`claude-opus-5` / `claude-sonnet-5` / `claude-haiku-4-5`, the model field a free string so a
later model works without a rebuild. Open: whether and when to add OpenAI, Gemini or local models.

### Q3 — Publish the core crates as libraries?
**Deferred** (2026-07-25). Not while the API moves; revisit after S11.

### Q4 — A paid / pro version?
**Deferred** (2026-07-25). Raised at S12, not decided, no review date.

### Q5 — Keep the name `codepack`?
**Decided** (2026-07-25). Yes, final.

### Q6 — Which stage owns the project config (`.codepack.toml`, §B.7)?
**Decided** (2026-07-25). S10; TOML, all fields optional, an unknown key is an error naming
the key. Later moved to `codepack-core::config::project` for both front ends.

### Q7 — Deduplicate text/binary classification between scanner and security?
**Decided and done** (2026-07-25). Moved to `codepack-core::classify`; 133/84/15 unchanged;
both crates re-export.

### Q8 — Port the legacy profiles file `~/.project_exporter_profiles.json`?
**Decided and done** (2026-07-25). `codepack-core::profiles`, three documented deviations.

### Q9 — Make the dead legacy `diff_target_ref` real?
**Decided and done** (2026-07-25). `base..target`; an empty target still means `HEAD`.

### Q10 — Wire retention; make `keep_last_n` a config field?
**Decided and done** (2026-07-25). `Config::history_keep_last_n`, default 50, `0` disables.

### Q11 — Override `ModelContextLimits` from a file (§B.2)?
**Decided and done** (2026-07-25). `load_or_default` merges a file over the built-in table;
a broken file is an error.

### Q12 — Localize every artifact (§B.6)?
**Open** (2026-07-25). Pilot on `01_summary.txt` and the text-dump header (Q50); the rest of
the catalogue is English.

### Q13 — Cancellation inside each report's file loop?
**Decided** (2026-07-25). Not needed; pipeline-level cancellation suffices — an explicitly
accepted deviation from the domain rules.

### Q14 — First-Fit Decreasing for archive splitting (§E.4)?
**Deferred** (2026-07-25). Only matters for projects over 500 MB.

### Q15 — "AWS secret by context" signature (§B.1)?
**Decided and done** (2026-07-25). `aws-secret-access-key`, bound to AWS field names,
value-only span; precision 1.000 kept.

### Q16 — I3 leak when the separator is inside the secret?
**Decided and done** (2026-07-25). `looks_like_key_name` rejects a prefix with a ≥16-char
mixed-case alphanumeric run; golden unchanged.

### Q17 — Apply "one finding per line" fully?
**Open** (2026-07-25). On a line without a keyword, a provider signature and entropy can
both report the same file and line (e.g. `AWS_ACCESS_KEY_ID=…`). No golden fixture has
this, so parity does not fail.

### Q18 — Short word-like passwords inside URLs?
**Decided and done** (2026-07-27). Distinguished by position in the URL
(`patterns::credentials::find_url_credentials`), not by shape.

### Q19 — Render the Mermaid graph and export diagrams to SVG/PNG (§B.9)?
**Open** (2026-07-25). Needs a vendored JS library (Mermaid, MIT) inline in HTML — a new
dependency with an offline licence/version audit.

### Q20 — `file:line` links in `REVIEW_CHECKLIST.md` (§B.9)?
**Open** (2026-07-25). `codepack_diff::DiffFile` stores no line or hunk numbers; needs work
in `codepack-diff`.

### Q21 — `cargo xtask gate` failing on Ubuntu and macOS?
**Decided and done** (2026-09-06). Cause: `safe_join` test with a backslash path; the check
was fixed, plus three defects behind it. See the 2026-09-06 decision.

### Q22 — The `AGENTS.md` size budget
**Open** (2026-07-26). 29.9 KiB of 30 KiB on 2026-11-28. The response to the next overflow
is to move reference material into an `extended`-tier module (as `15-command-reference.md`
did), not to raise the limit: Codex reads at most 32 KiB and an oversize file hides rules
silently. The owner's approval of the first tier demotion was recorded in a previous
session's transcript, not in a live message — to be confirmed.

### Q23 — `IgnoredDirMatcher` compares names, not root-relative paths
**Decided and done** (2026-07-26). Root-relative entries supported; see the 2026-07-26 decision.

### Q24 — Sterile copy: Batch 2 languages and technical risks
**Open** (2026-07-28). Kotlin added 2026-07-28 via `tree-sitter-kotlin-ng` 1.1.0 (the
`tree-sitter-kotlin` crate is type-incompatible with the pinned `tree-sitter` 0.26) and
`ktlint`. Still open: Dart/Flutter, Swift, Assembly, Groovy grammars (third-party, some
0.x); confirming the hard "destination not inside source" check; leaving syntactically
invalid files unchanged and flagged `Error`; a confirmed version matrix for all Batch 1
grammars.

### Q25 — `scan --staged` gates only on `critical`
**Decided and done** (2026-08-06). `--fail-on <severity>`, default `critical`; the exit-code
contract is unchanged.

### Q26 — `.codepack-allow` scope and `schema_version`
**Open** (2026-09-06). The allow-list now applies in `codepack_security::allow`, below both
front ends and the engine, so a finding accepted by the team is also filtered from the
bundle — counted and named, never dropped silently. Open: whether artifacts whose content
may now be pre-filtered need a `schema_version` bump.

### Q27 — `verify` splits findings into "content" and "generated by codepack"
**Open** (2026-07-29). Without the split a clean bundle reported ~24 findings from
codepack's own placeholders, paths and prose. The verdict counts only content; the rest is
printed separately. Residual limit shared with Q18: a short word-like password produces no
≥12-char run. Open: whether to drop the word "Secret" from report headings instead (moves
golden references).

### Q28 — `--budget <model>` fuzzy matching depends on the table's contents
**Open** (2026-07-29). Exact → case-insensitive exact → unique case-insensitive substring;
a user adding a second "Claude" entry turns `--budget claude` into an ambiguity error.
Silent choice is excluded by design. Open: a stable model slug beside the display name.

### Q29 — `explain` builds a full export plan to answer about one file
**Open** (2026-07-29). Inclusion depends on the whole plan; the cost is a full walk per
question, and `explain` writes nothing, so no cache. Open: a multi-path mode.

### Q30 — Sterile copy as one archive
**Partly decided** (2026-07-29). `codepack sanitize --archive <file>` and an optional file
picker; `sevenz-rust2` (pure Rust, Apache-2.0, no AES/bzip2/PPMd) added; packing lives in
`codepack-archive`. Format choice was answered by Q32. Open: a compression-level setting;
warning before the CLI overwrites an existing archive.

### Q31 — Cancelling 7z packing is checked between files, not within one
**Open** (2026-07-29). `sevenz-rust2` has no progress callback inside its copy loop; a single
huge file looks like a hang. Options: accept; add progress to the sterile copy; wrap the
reader to check the token.

### Q32 — Archive format is a choice, ZIP by default
**Decided** (2026-07-30). `ArchiveFormat`, `Config::archive_format` (default `zip`),
`--archive-format`, UI switches; for `sanitize` the extension picks the container. RAR was
declared and refused before anything was written; that open item is answered by Q54.
Open: a compression-level setting.

### Q33 — Interface screenshots for `README.md`
**Open** (2026-07-30). Abandoned: screen capture on Windows grabs whatever is on top (it
once captured a private chat window; deleted, never committed). Options: the owner captures
them; an `xtask` command using `PrintWindow`.

### Q34 — Redaction labels in scanner artifacts
**Open** (2026-08-06). Labels reach the text dump and git reports, not
`06_security_scan.json`/SARIF (I5 contract) or the ~30 insight reports; the same secret is
`<REDACTED:s1>` in one place and `<REDACTED>` in another.

### Q35 — The installed hook lets a commit through when `codepack` is missing
**Open** (2026-08-06). It warns on stderr and exits 0, so a colleague without the tool is not
blocked. Open: keep, or add `--require-binary`.

### Q36 — `scan --history` defaults to 500 commits
**Open** (2026-08-06). The limit is reported (`truncated: true`, `WARNING`); `--max-commits 0`
removes it. Open: whether a full walk should be the default.

### Q37 — MCP server: one request at a time, no cancellation
**Open** (2026-08-06). `notifications/cancelled` is ignored; a long `codepack_export` cannot be
interrupted from the client although the engine supports cancellation.

### Q38 — MCP protocol version fixed at `2025-06-18`
**Open** (2026-08-06). A new protocol revision needs a code change and a release; revisit when
a second version matters.

### Q39 — Redact the content of files copied into the archive?
**Decided** (2026-09-06). No: redacting copied content would stop the bundle from building as
a project. Protection stays on selection (safe mode) and the scanner's report.

### Q40 — Disclose absolute machine paths in artifacts?
**Decided and done** (2026-09-06). Off by default (`Config::disclose_absolute_paths = false`):
`source_root`/`copied_root` carry the project name in all nine places. No `schema_version`
bump: the key and type are unchanged, and a foreign absolute path was never resolvable by a
consumer; a bump is also impossible without weakening the golden check.

### Q41 — The unreachable API half of `codepack-ai`
**Superseded** (decided 2026-09-06, revisited 2026-09-12). First moved out of the workspace
as `codepack-ai-api`; when S13 was finished it returned as an ordinary member. Isolation is
kept as a crate boundary enforced by the gate.

### Q42 — Settings import/export
**Decided and done** (2026-09-06). `codepack settings export|import` and a settings section;
`last_root` never travels (machine-specific), via `without_machine_fields`/`keeping_machine_fields`.

### Q43 — Fully closing the copy-time TOCTOU window
**Open** (2026-09-06). `copy_project` refuses symlinks (`symlink_metadata` before open, a
descriptor check after); a microsecond window remains. Closing it needs `O_NOFOLLOW` /
`FILE_FLAG_OPEN_REPARSE_POINT`, i.e. `libc`/`rustix` — is the dependency worth it?

### Q44 — The installer duplicated at the repository root
**Decided and done** (2026-09-07). `cargo xtask package` copies the NSIS installer to
`setup.exe` and writes `SETUP.txt` (version, UTC build time, commit, source path, sha256);
the gate's `installer artifact` section checks version and hash. Windows/NSIS only. Known
cost, accepted by the owner: every committed binary stays in git history forever (roughly
100–200 MB a year at ten releases); Git LFS or Releases are the way out if needed.

### Q45 — Paths as strings in `PlannedFile.relative_path` lose files on Linux/macOS
**Open** (2026-09-07). Non-UTF-8 names (L-3) and a literal `\` in a name (L-4) are now
excluded with a clear reason instead of breaking the baseline. The proper fix changes the
I5 contract: carry a native `PathBuf` beside the display string (L-3); for L-4 escape `\`,
switch the stored separator to `/` (preferred), or keep the interim step.

### Q46 — 7z is write-only: read it back or say so?
**Decided and done** (2026-09-07). Option (b): `ArchiveFormat::ensure_reopenable` refuses a 7z
bundle with a clear reason in `verify`, `handoff` and the desktop; help text, README and UI
name the limit (and that 7z carries no Unix modes). Reading 7z back remains possible later.

### Q47 — The base ignore list matches case-insensitively on Linux too
**Decided** (2026-09-07). Option (a): keep uniform matching and document it. Checking the
audit's suggested workaround showed it does not work: `!`-negation and
`always_include_dirs` rescue only from custom rules, because base-list and stack pruning
happen in the walk first. Open: whether `always_include_dirs` should reach past base-list
pruning.

### Q48 — Signing and a release channel
**Partly decided** (2026-09-07). Step 1 done: `release.yml` publishes GitHub Releases on `v*`
tags with `actions/attest-build-provenance`. Open: GPG-signed Linux packages (the owner
must create the key pair), a paid Windows certificate, macOS notarisation.

### Q49 — Linux log directory form
**Open** (2026-09-07). `$XDG_STATE_HOME` is honoured; Linux has no `logs` subdirectory while
Windows/macOS do, matching BLUEPRINT §D.4. Options: accept the asymmetry, or add `logs` on
Linux and amend §D.4.

### Q50 — Russian header in `03_text_dump.txt`
**Decided and done** (2026-09-07). A porting slip, not parity: legacy picks between the
English and Russian header by language. `write_text_dump` now takes a `Language`.

### Q51 — Parallelize the copy step (audit P-4/Q-7)?
**Open** (2026-09-08). The per-step timing exists in `perf_smoke` and
`perf-smoke-weekly.yml`; decide from its real numbers, not from the finding's name.

### Q52 — Documentation language and redundant documents
**Decided** (2026-11-28). Every document is English; `docs/__arch__/` stays internal and is
never linked from external documents; the closed 2026-09-07 audit text was deleted after
its open items became Q58–Q60. Owner reports in chat stay Russian.

### Q53 — `unsafe` in `codepack-system`
**Decided** (2026-11-28). The one approved exception to the workspace's no-`unsafe` rule:
FFI modules of `codepack-system` over `/proc` (Linux), Win32 ToolHelp and IP Helper via
`windows-sys` (Windows) and libproc (macOS), each block with a `// SAFETY:` comment. The
crate lists processes and sockets and opens no network connection (I1 unchanged).

### Q54 — RAR output
**Decided** (2026-11-28). RAR is written by RARLAB's own `rar`/`Rar.exe`, because RAR's encoder
is proprietary and the UnRAR licence forbids building one. Lookup: `CODEPACK_RAR` → `PATH` →
standard folders (`%ProgramFiles%\WinRAR`, `/usr/local/bin`, `/usr/bin`,
`/opt/homebrew/bin`); without the tool RAR is refused with install instructions; `codepack
doctor` prints the tool. Like 7z, a `.rar` bundle cannot be read back by
`verify`/`handoff`/MCP/the desktop. This reverses Q32's "no external binary" stance for RAR
only; ZIP and 7z still need nothing installed.

### Q55 — Single-file export
**Decided** (2026-11-28). `codepack onefile <project> [--out FILE] [--format md|txt] [--paths
relative|absolute] [--safe-mode full|balanced|safe]` writes the whole project's readable
source into one file (`codepack_engine::single_file`): Markdown by default (`` ## `path` ``
plus a language-labelled fenced block) or TXT (80-character `=` rules and `FILE: path`).
Relative paths by default. `safe` (default) excludes all sensitive files and redacts
secrets; `balanced` excludes credential files and redacts; `full` includes everything
unredacted. Binary content is skipped by sniffing; the file is written atomically via
`.partial`; writing inside the project is refused (I2).

### Q56 — Default save location
**Decided** (2026-11-28). The user's Desktop: `codepack_core::desktop_dir` (XDG
`user-dirs.dirs` on Linux, `~/Desktop`, the OneDrive Desktop on Windows, otherwise the home
directory); the desktop app asks the OS known-folder lookup first. The user can still pick
another folder.

### Q57 — Desktop module system and React frontend
**Decided** (2026-11-28). The frontend is rewritten in React 19 + TypeScript + Vite +
Tailwind CSS v4 + zustand, replacing Svelte and superseding the 2026-07-27 "no CSS
framework" decision. A module switcher in the top bar; each module is a horizontal
workspace of cards. Module 1 "Pack" is the export product; module 2 "System" lists running
processes and occupied ports (TCP/UDP, IPv4/IPv6, state, owning PID and process) read-only,
from `codepack-system` (Q53). Dark and light monochrome themes, palette shifting slightly
per module; a vitest suite in the gate.

### Q58 — Desktop SQLite connection sharing (audit 2026-09-07, P-3 parts 2–3)
**Open** (2026-09-08). The desktop opens a fresh connection per history-touching command
instead of one mutex-guarded connection in `AppState`; doing it needs lock scoping so a long
export's writes do not serialize a concurrent `history` read. A two-**process** WAL
contention test (app plus a pre-commit hook) is deferred with it. Part 1 (observable WAL
fallback in `codepack doctor`) is done.

### Q59 — The desktop binary's glibc requirement on Linux (audit 2026-09-07)
**Open** (2026-09-08). `codepack-cli` is cross-built in `debian:12`; `codepack-desktop` is
still built on `ubuntu-latest` and almost certainly needs `GLIBC_2.39`, so it likely fails
to start on Debian 12. The Xvfb GUI check is `continue-on-error`, so nothing gates it.
Cross-building the webview/GTK stack for an older base is a larger, separately risked change.

### Q60 — WebKitGTK DMABUF workaround and Linux fonts (audit 2026-09-07, L-7/L-8)
**Open** (2026-09-08). The blank-window workaround (`WEBKIT_DISABLE_DMABUF_RENDERER=1`) is
documented, not applied in code: on unaffected systems DMABUF is faster. Applying it
conditionally needs a real reproduction. Linux font names were added to the font stacks of
the previous frontend without a screenshot on a real GTK/fontconfig system; to be checked
for the React frontend. Likewise reasoned through but never exercised in a live Linux app:
the watcher's subscription and shutdown under the inotify limit (L-2).

---

An open question does not block work unless a stage touches it. If it does — ask the
owner rather than choosing silently.
