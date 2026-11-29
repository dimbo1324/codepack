# Owner decisions and open questions

> The log of decisions that constrain the project's future. A decision made in chat and
> not written here does not exist: the next session will not know about it.
>
> Translated to English and condensed on 2026-11-28 (Q52). Revised against the code on
> 2026-11-29: questions the code had already answered were closed, the decisions of the
> unreleased post-2.2.0 work were recorded, and every open question now carries a
> recommendation, an implementation sketch and a rough effort. Question IDs (`Q1`…) are
> stable and referenced from code — never renumber them.

**Contents:** [Decisions](#decisions) (chronological) · [Open questions](#open-questions)
(the work list, with recommendations) · [Closed questions](#closed-questions) (by ID).

**Target state** (owner, 2026-11-29). Before development pauses for about nine months, the
*Open questions* section is empty: each question is implemented or closed by an owner
decision, then moved to *Closed questions* with one line saying how and when. The
decisions log stays — it is the reasoning the next session needs.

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


### 2026-11-29 — Module improvements after 2.2.0 (unreleased)

Owner instruction: implement everything proposed after release 2.2.0. The work was merged
into `main` unfinished, on the owner's instruction; the version is still 2.2.0 and there
is no tag. What remains is in `HANDOFF.md` §5–§7.

- **Module "System" is no longer read-only.** Lower/restore priority, suspend/resume, ask
  to close, kill, kill with child processes — each confirmed in the interface and
  reachable only through `codepack_system::VerifiedTarget`, which holds a process handle
  (Windows) or a pidfd (Linux), so a reused PID is never hit. System and critical
  processes, codepack's own family, other users' processes and unidentified processes are
  refused. This widens the read-only scope of Q53 and Q57; I1 is unchanged — sockets are
  listed, never opened.
- **Five modules:** Pack, System, Disk, Environment, Autostart (`Alt+1`…`Alt+5`). New
  read-only crates `codepack-disk` (usage, largest files, reclaimable directories) and
  `codepack-environment` (tool versions, variables with secrets masked, `PATH`).
- **Consent version 2** (first run and installer) covers process control and the new
  modules.
- **`.7z` and `.rar` bundles are readable** wherever `.zip` is, through one validated
  extractor (`codepack-archive::restore`). Supersedes Q46's write-only answer and Q54's
  read-back limit.
- Single-file export gains a plan without writing, a project tree, splitting by a token
  limit, a scope (all / uncommitted / since the last export), per-file overrides and a
  clipboard copy; `history --compare BASE TARGET` compares two export runs.
- Held for the owner: auto-update (Q1) and paid code signing (Q48).

### 2026-11-29 — No binaries in the repository (reverses Q44)

`setup.exe` and `SETUP.txt` were removed from the tree and are ignored; the gate's
`installer artifact` section accepts their absence; the vendored Inno Setup executable was
removed from the legacy archive. The owner builds Windows executables locally, and GitHub
Releases carry the published ones. Old blobs stay in git history — it is not rewritten.
`release.yml` gained a macOS `.dmg` leg and signing steps that run only when the signing
secrets exist.

### 2026-11-29 — The open list is emptied before a long pause

The owner plans to return in about nine months and wants the project finished and usable
meanwhile. Order: finish `HANDOFF.md` §5, then resolve every open question below —
implement it or close it by decision. The recommendations are the assistant's; each
becomes a decision only on the owner's yes. The context that shapes them: codepack is free
and open source, used by its author and by anyone who wants it, and it is not sold.

### 2026-11-29 — Random bytes come only from the OS generator; no hardware TRNG

The owner asked whether hashing or cryptography built on true (hardware) random numbers
would help. Decision: no true-random-number source is added.

- **Hashing stays deterministic — that is a contract, not a weakness.** Snapshot hashes,
  `.codepack-allow`/`--baseline` fingerprints (`codepack-core::allowlist`), `SHA256SUMS.txt`,
  golden references and numbered redaction labels all work *because* equal input gives
  equal output across runs and machines. Fingerprints need no salt or key: the secret is
  never an input, only the rule, the path and the already-redacted message (I3).
- **Wherever random bytes are needed, they come from the operating system's CSPRNG**
  (`BCryptGenRandom`, `getrandom(2)`, `getentropy`), which is itself continuously seeded
  from hardware entropy — the NIST SP 800-90 construction. A raw TRNG read directly (CPU
  instruction, USB device) can be biased or fail silently and is not on every platform; a
  remote quantum service would break I1. Today this already holds: TLS through
  `rustls`/`ring`, temporary names through `tempfile`.
- **The rule for any future code:** random bytes are taken only through `getrandom` (already
  in the dependency graph) behind one `codepack-core` function; a generator error fails the
  operation, never falls back; time, PIDs or `Math.random` are never a source. Seeded
  pseudo-randomness stays right for tests and fuzzing, where reproducibility is the point.
- **Not planned:** encrypted bundles (ZIP AES-256 would be the one feature needing random
  salts and IVs; ZIP AES leaves file names visible and `sevenz-rust2` has no AES). Users
  who need it encrypt the bundle with an external tool (`age`, 7-Zip). Wanting it later is
  a new question. A unique, non-secret id such as the desktop's `new_run_id` needs a
  counter or a UUID, not cryptography.

### 2026-11-29 — A lead and two senior subagents

Work is organized as a team of three: the main session is the tech lead and team lead
(Claude Opus 5.5, effort `high`); two senior-plus subagents, `codepack-senior-alpha` and
`codepack-senior-beta` (Claude Sonnet 5.5, effort `medium`), implement what the lead
assigns, one task at a time, each reviewed before the next. Their definitions are in
`.claude/agents/` with Codex mirrors in `.codex/agents/`; `CLAUDE.md` describes the
structure. The lead merges and runs the full gate; nothing is pushed or released until
the owner has tested the Windows build by hand.

### 2026-11-29 — Every recommendation below is accepted; licence `MIT OR Apache-2.0`

Owner answer, 2026-11-29: «Принять все (рекомендую)». Each open question is resolved
exactly as its **Recommendation** says — implemented where it says implement, closed where
it says close — and moved to *Closed questions* as it lands. This includes the Q22 tier
move of the repository map. Q61: the licence is `MIT OR Apache-2.0`, copyright holder
`dimbo1324`. The lead builds the Windows installer for the owner's manual test; the
working copy is cleaned only after that.

### 2026-11-29 — The product is renamed `homedeck` (supersedes Q5)

Owner instruction, 2026-11-29: «homedeck - да, хороший вариант. Переименуй везде в проекте
homedeck, а сам репозиторий я потом перименую на гит-хаб». The product is growing into a
modular set of tools for everyday work on a PC, which "codepack" no longer describes;
`homedeck` reads as *home* (everything stays on the user's machine) and *deck* (the
interface is a deck of modules of cards). Candidates considered: `homedeck`, `hearthkit`,
`workhaven`; `hearth`, `deckhand`, `locus` were already taken on crates.io.

Scope: crates, binaries, the desktop identifier, environment variables, project files,
MCP names, scripts, CI, rule modules, assistant workspaces and current documentation.
Kept on purpose: history (the decisions log, `CHANGELOG.md` entries of past releases, git
history) and the legacy archive's file name, which name what existed then. A user's
existing settings, history database and project files keep working: the old names are
read as a fallback and the data directory is migrated. The GitHub repository is renamed
by the owner afterwards; manifests already point at the new URL.

---

## Open questions

Status values: **open**, **partly decided**, **deferred**. "Owner" decides every question
unless stated otherwise. Each entry ends with a **Recommendation**, **How** (where in the
code and what to do) and a rough **Effort** for one focused session.

### Suggested order

1. **Q61** (licence) — first: without one the public code may not legally be used, and Q48
   depends on it.
2. **Q22** (rule budget) — before `HANDOFF.md` §5 item 3 updates the rule modules, or the
   gate fails on `sync-agents --check`.
3. **Q62, Q63** (process-control safety) — before any release that ships the System
   actions.
4. Small code changes: **Q17, Q20, Q30, Q31, Q43, Q65, Q66, Q67**, and **Q2**'s model list.
5. CI and delivery: **Q59, Q48** (GPG part), **Q60** (one real Linux check), **Q33**
   (screenshots).
6. Close by decision, no code: **Q1, Q3, Q4, Q12, Q14, Q19, Q24, Q26, Q27, Q28, Q29, Q34,
   Q35, Q36, Q38, Q45, Q47, Q49, Q51, Q58, Q64** — one owner answer can close them
   together, each with the recommendation below as its decision.

When the list is empty: bump the version (2.3.0), write the `CHANGELOG.md` section, tag
`v2.3.0` so `release.yml` publishes builds matching `main` (owner decision), and delete
`HANDOFF.md`. Otherwise a user who downloads a release gets 2.2.0 while `main` describes
2.3.

### Q1 — Auto-update (S14)?
**Open** (2026-07-22; held 2026-11-29). Nothing in the product checks for updates.

**Recommendation: close — no auto-update.** An updater contradicts I1 (only
`codepack-ai-api` reaches the network, and only on an explicit user action) and needs its
own signing key to be safe. For a free tool released a few times a year, the Releases page
is enough.

**How:** no code. A README "Updating" paragraph: download the new installer or package
from Releases and install it over the old one; settings and history are kept. Note "no
auto-update, by decision" in the ROADMAP S14 status.
**Effort:** under an hour.

### Q2 — Which models and providers in S13?
**Partly decided** (2026-07-27). Anthropic only, behind `AiProvider`; the built-in list is
`claude-opus-5` / `claude-sonnet-5` / `claude-haiku-4-5` and the model field is a free
string, so a later model works without a rebuild. Open: other providers; no complete live
exchange has been made (needs the owner's key).

**Recommendation: close as "Anthropic only"; refresh the list; make one live exchange.**
Every extra provider is another request format, key slot and test to maintain, and local
models are already served by S13's offline handoff to an agent on the machine.

**How:** in `crates/codepack-ai-api/src/providers/anthropic.rs` replace the built-in list
with the current models `claude-opus-5-5`, `claude-sonnet-5-5`, `claude-haiku-5-5`
(search the tree for `claude-opus-5` to update tests and any interface default). Then, with
the owner's key: `codepack key set`, `codepack ask <bundle> "<question>"`; record the result
in the ROADMAP S13 status and drop the "no live exchange" debt from
`docs/architecture/overview.md`.
**Effort:** one hour plus the owner's key.

### Q3 — Publish the core crates as libraries?
**Deferred** (2026-07-25). Not while the API moves.

**Recommendation: close — not published.** The application and the CLI are the product;
a published API would have to be kept stable for nobody in particular. The `cargo publish`
deny in `.claude/settings.json` stays.
**Effort:** none.

### Q4 — A paid / pro version?
**Deferred** (2026-07-25). Raised at S12, not decided.

**Recommendation: close — no.** codepack is free and open source; no tiers, no licence
keys, no feature marked paid. The licence itself is Q61.
**Effort:** none.

### Q12 — Localize every artifact (§B.6)?
**Open** (2026-07-25). Pilot on `01_summary.txt` and the text-dump header (Q50); the rest
of the catalogue is English.

**Recommendation: close — artifacts stay English, the interface is localized.** Artifacts
are read mostly by AI assistants and developers; translating some thirty reports doubles
the strings to maintain and the golden checks. The pilot stays as it is.

**How:** a one-line note in BLUEPRINT §B.6 (product intent, so by owner agreement).
**Effort:** 15 minutes.

### Q14 — First-Fit Decreasing for archive splitting (§E.4)?
**Deferred** (2026-07-25). Only matters for projects over 500 MB.

**Recommendation: close — keep First-Fit-by-group.** It is legacy parity with a
deterministic member order; the difference shows only on bundles split into volumes. If
ever wanted: sort the entries inside each group by size, descending, in
`crates/codepack-archive/src/plan.rs`, and accept a golden divergence.
**Effort:** none.

### Q17 — Apply "one finding per line" fully?
**Open** (2026-07-25). On a line without a keyword, a provider signature and entropy can
both report the same file and line (e.g. `AWS_ACCESS_KEY_ID=…`). No golden fixture has
this, so parity does not fail.

**Recommendation: implement.** The duplicate inflates the counts in the summary and adds
noise to SARIF.

**How:** in `codepack-security`'s per-line aggregation, after signatures and entropy have
run on a line, drop an entropy finding whose span overlaps a provider-signature finding on
the same line — the signature is more specific and keeps its severity. Add a corpus case
with that line; precision and recall may not drop (I9). The format is unchanged, so no
`schema_version` bump.
**Effort:** 2–3 hours.

### Q19 — Render the Mermaid graph and export diagrams to SVG/PNG (§B.9)?
**Open** (2026-07-25). Would need a vendored JavaScript library inline in the HTML.

**Recommendation: close — no vendored Mermaid.** The reports already emit ` ```mermaid `
blocks, which GitHub, GitLab, VS Code and most Markdown viewers render natively. Rendering
them in the offline dashboard means bundling and auditing about 3 MB of JavaScript under a
no-remote-source CSP. Diagram export is out of scope.

**How:** a note in BLUEPRINT §B.9 (owner agreement).
**Effort:** 15 minutes.

### Q20 — `file:line` links in `REVIEW_CHECKLIST.md` (§B.9)?
**Open** (2026-07-25). `codepack_diff::DiffFile` holds `relative_path`, `status` and
`old_path` only — no line or hunk numbers.

**Recommendation: implement a light version** — one link per changed file, to its first
changed hunk. Clickable `path:line` in VS Code and most terminals is what makes a review
checklist usable.

**How:** in `crates/codepack-diff/src/selection/`, when building the selection, run
`git2::Diff::foreach` with a hunk callback and keep the first hunk's `new_start` in a new
field `first_changed_line: Option<u32>` (an internal type, not a contract). The checklist
writer in `codepack-reports` renders `` `path:line` `` when it is present. Markdown reports
are compared by presence only, so golden references do not move. Tests over a repository
created through `git2`. Closing it as "won't do" is also acceptable.
**Effort:** half a day.

### Q22 — The `AGENTS.md` size budget
**Open** (2026-07-26). 30,648 bytes against a 30 KiB (30,720-byte) limit on 2026-11-29 —
72 bytes of headroom. `HANDOFF.md` §5 item 3 must add the new crates and the
process-control rules to modules 10 and 12, which will overflow and fail the gate. Codex
reads at most 32 KiB, so the limit is not raised. The owner's approval of the first tier
demotion was recorded in a transcript, not in a live message.

**Recommendation: demote the repository map.** Split the crate list out of
`.ai/project/10-project-map.md` into a new extended-tier module
(`16-repository-map.md`, marked `<!-- tier: extended -->`): it is lookup material that
grows with every crate, while the guardrails and the language and documentation policies
stay always loaded. That frees about 1.5–2 KiB. Moving content out of the compiled entry
point needs the owner's yes (`08-rules-evolution.md`); that yes also confirms the earlier
demotion of `15-command-reference.md`.

**How:** create the module, move the section, leave a one-line pointer in module 10, add
`@.ai/project/16-repository-map.md` to `CLAUDE.md`, write an `.ai/CHANGELOG.md` entry, run
`cargo xtask sync-agents`, and commit all of it together.
**Effort:** one hour.

### Q24 — Sterile copy: Batch 2 languages and technical risks
**Open** (2026-07-28). Done since: a destination or archive inside the source is refused
(`SanitizeError::DestinationInsideSource`, `ArchiveInsideSource`); a file that fails is
reported as `FileOutcome::Error`; Batch 1 grammars and Kotlin are pinned with their
reasons in the root `Cargo.toml`, which is the version matrix. Still open: Dart/Flutter,
Swift, Assembly and Groovy grammars.

**Recommendation: close — no Batch 2 grammars.** They are third-party, some at 0.x, and as
Kotlin showed may not build against `tree-sitter` 0.26. Files in those languages are
already copied unstripped and named in the report as not covered, which is honest. Add a
language later only for a real need.

**How:** one check before closing — a syntactically invalid file must reach the copy
byte-identical; add a test if none covers it.
**Effort:** one hour.

### Q26 — `.codepack-allow` scope and `schema_version`
**Open** (2026-09-06). The allow-list filters accepted findings below both front ends, and
every filtered finding is counted and named. Open: whether pre-filtered artifacts need a
`schema_version` bump.

**Recommendation: close — no bump.** The artifacts' structure is unchanged; I5 governs the
format, not which findings a team accepted.
**Effort:** none.

### Q27 — `verify` splits findings into "content" and "generated by codepack"
**Open** (2026-07-29). The verdict counts only content findings. Open: whether to drop
"Secret" from report headings instead.

**Recommendation: close — keep the split, keep the headings.** Renaming moves golden
references and gains nothing the split has not already fixed.
**Effort:** none.

### Q28 — `--budget <model>` fuzzy matching depends on the table's contents
**Open** (2026-07-29). A second "Claude" entry turns `--budget claude` into an ambiguity
error.

**Recommendation: close as accepted.** The error names the candidates
(`an_ambiguous_model_names_the_candidates_instead_of_guessing`), nothing is chosen
silently, and the exact name always works. A slug is worth adding only if someone
complains.
**Effort:** none.

### Q29 — `explain` builds a full export plan to answer about one file
**Open** (2026-07-29). One walk per question.

**Recommendation: close as accepted.** A walk takes seconds even on large trees, and an
agent over MCP asks per path anyway. If it ever matters: `explain <project> <path>...`
building the plan once, with a JSON array.
**Effort:** none.

### Q30 — Sterile copy as one archive
**Partly decided** (2026-07-29). `codepack sanitize --archive <file>` and a file picker
exist. Open: a compression-level setting (also Q32's leftover); a warning before the CLI
overwrites an existing archive — the packer writes a staging file and renames it over the
target, and no existence check was found on the CLI path.

**Recommendation: refuse to overwrite; no compression setting.** A silent overwrite can
destroy a previous archive; a level setting means a config field, a flag, an interface
control and tests for a few percent. Level 6 stays (`build.rs`, `pack/zip_writer.rs`).

**How:** before packing, if the archive path exists, return a new `SanitizeError` naming
the file, unless `--force` is given. The desktop's save dialog already asks the OS
question. One CLI test for each branch.
**Effort:** 1–2 hours.

### Q31 — Cancelling 7z packing is checked between files, not within one
**Open** (2026-07-29). A single huge file looks like a hang; ZIP behaves the same
(`crates/codepack-archive/tests/cancellation_mid_file.rs` characterizes it).

**Recommendation: implement a cancellable reader.**

**How:** in `codepack-archive/src/pack/`, wrap each source `File` in a small
`CancellableRead<R>` whose `read` checks the `CancellationToken` (an atomic, so cheap) and
returns `io::Error::other(…)` once cancelled — not `ErrorKind::Interrupted`, which
`io::copy` retries. Map that error to the existing cancelled outcome and delete the
staging file. Both the ZIP and the 7z writers read from a `Read`; for RAR, check that a
cancel kills the child process. Turn the characterization test into an assertion.
**Effort:** 2–4 hours.

### Q33 — Interface screenshots for `README.md`
**Open** (2026-07-30). Abandoned once because screen capture on Windows grabs whatever is
on top.

**Recommendation: the owner captures them from the browser build.** Outside Tauri the
interface runs on its built-in mocks for every command (`apps/desktop/ui/src/api/mock/`),
so a plain browser window shows realistic data and nothing private.

**How:** run the Vite dev server, open it in a browser, capture three or four screens
(Pack, System, Disk, the result card) with the browser's own "capture screenshot" or
`Win+Shift+S` on that window, save them as PNG under `docs/images/` (each under 300 KB),
and replace the README's "Screenshots" paragraph with them.
**Effort:** 30 minutes, the owner's hands.

### Q34 — Redaction labels in scanner artifacts
**Open** (2026-08-06). Labels reach the text dump and git reports, not
`06_security_scan.json`/SARIF or the insight reports.

**Recommendation: close as accepted.** Labels are off by default, and the scan JSON and
SARIF are I5 contracts — labels there need a schema bump for little benefit. Say in the
README where labels apply.
**Effort:** 15 minutes.

### Q35 — The installed hook lets a commit through when `codepack` is missing
**Open** (2026-08-06). It warns on stderr and exits 0.

**Recommendation: close — keep warn-and-pass.** A colleague without the tool is not
blocked; the hard check is the scan in CI (`action.yml`). If a strict mode is ever wanted:
the generated hook (`crates/codepack-cli/src/commands/init.rs`) exits 1 when
`CODEPACK_HOOK_STRICT=1` is set.
**Effort:** none.

### Q36 — `scan --history` defaults to 500 commits
**Open** (2026-08-06). The limit is reported; `--max-commits 0` removes it.

**Recommendation: close — keep 500.** A full walk of a large history can take minutes on
every run, and the truncation is visible.
**Effort:** none.

### Q38 — MCP protocol version fixed at `2025-06-18`
**Open** (2026-08-06). `PROTOCOL_VERSION` in `crates/codepack-cli/src/mcp/protocol.rs`.

**Recommendation: close — keep it fixed.** Current clients accept it. If one refuses
later: keep a list of supported versions there and answer with the client's requested
version when it is in the list, as the protocol's negotiation intends.
**Effort:** none.

### Q43 — Fully closing the copy-time TOCTOU window
**Open** (2026-09-06). `copy_project` refuses symlinks (`symlink_metadata` before open, a
descriptor check after); a microsecond window remains. The question was whether a
`libc`-level dependency is worth it.

**Recommendation: implement — the dependency cost is gone.** `libc` and `windows-sys` are
already workspace dependencies (through `codepack-system`), so nothing new enters
`Cargo.lock`, and no `unsafe` is needed.

**How:** in `crates/codepack-engine/src/copy.rs::copy_regular_file`, open the source with
`std::os::unix::fs::OpenOptionsExt::custom_flags(libc::O_NOFOLLOW)` (a link fails with
`ELOOP`), and on Windows with `std::os::windows::fs::OpenOptionsExt::custom_flags(
FILE_FLAG_OPEN_REPARSE_POINT)` followed by a check on the open handle's metadata that it is
not a reparse point. Keep the `symlink_metadata` pre-check, rewrite the doc comment that
cites Q43, add `libc` (unix) and `windows-sys` (with `Win32_Storage_FileSystem`) to the
engine's target dependencies, and test with a link swapped in (the `#[cfg(unix)]`
helpers exist).
**Effort:** 2–3 hours.

### Q45 — Paths as strings in `PlannedFile.relative_path` lose files on Linux/macOS
**Open** (2026-09-07). Non-UTF-8 names and a literal `\` in a name are excluded with a
clear reason.

**Recommendation: close as accepted.** Such names are very rare, and the proper fix changes
the I5 contract of every plan and manifest artifact. The visible exclusion is the honest
behaviour.
**Effort:** none.

### Q47 — The base ignore list matches case-insensitively on Linux too
**Partly decided** (2026-09-07): uniform matching is kept and documented. One open point: whether `always_include_dirs` should reach
past base-list pruning.

**Recommendation: close — no.** The base list (`.git`, `node_modules`, build output)
protects every export; letting a project setting override it widens what can leave. It is
documented. If ever needed, the walker would consult `always_include_dirs` before pruning.
**Effort:** none.

### Q48 — Signing and a release channel
**Partly decided** (2026-09-07). Done: `release.yml` publishes GitHub Releases on `v*` tags
with `actions/attest-build-provenance`, and runs signing steps only when the secrets exist
— Windows `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD` (optional variable
`WINDOWS_TIMESTAMP_URL`); macOS `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
`APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`. Open: whether to
obtain any key or certificate. The macOS leg has never run.

**Recommendation: sign the checksums with GPG; buy no certificate.**

- **All platforms — implement.** Sign `SHA256SUMS.txt` with a detached
  `SHA256SUMS.txt.asc` in `release.yml`, from secrets `GPG_PRIVATE_KEY` and
  `GPG_PASSPHRASE`; publish the public key and the verify commands in the README. Free; the
  owner creates the key (`gpg --full-generate-key`, ed25519). One signature over the
  checksum file covers every artifact.
- **Windows — no paid certificate.** The README explains SmartScreen ("More info → Run
  anyway") and verification with `SHA256SUMS.txt` and `gh attestation verify`. Optional
  later: SignPath Foundation signs open-source projects for free — it needs an OSI licence
  (Q61), an application, and its own GitHub action rather than the `.pfx` path.
- **macOS — no Apple Developer Program** (paid yearly) unless the owner wants it. The README
  says how to open an unsigned app (right-click → Open, or `xattr -dr
  com.apple.quarantine /Applications/codepack.app`). The `.dmg` leg is checked once by
  `HANDOFF.md` §5 item 2.

**Effort:** GPG 1–2 hours; README 30 minutes.

### Q49 — Linux log directory form
**Open** (2026-09-07). Linux has no `logs` subdirectory while Windows and macOS do.

**Recommendation: close — accept the asymmetry.** It is the exact form BLUEPRINT §D.4
fixes, under a test (`crates/codepack-core/src/paths/`).
**Effort:** none.

### Q51 — Parallelize the copy step (audit P-4/Q-7)?
**Open** (2026-09-08). To be decided from the weekly performance numbers.

**Recommendation: decide from the last run, then most likely close.** Open the latest
`perf-smoke-weekly.yml` run and read the per-step breakdown of the 50k-file case. If the
copy is under about a third of the total, close as "won't do". Otherwise parallelize the
copy loop in `codepack-engine` with `rayon` over the planned files: directories created
first, cancellation checked per file, results kept in plan order.
**Effort:** 15 minutes to decide; about a day if parallelized.

### Q58 — Desktop SQLite connection sharing (audit 2026-09-07, P-3 parts 2–3)
**Open** (2026-09-08). One connection per history command (`commands/mod.rs`), not one
shared connection; no two-process WAL contention test.

**Recommendation: close as accepted.** A per-command connection with WAL and
`busy_timeout` is correct, and opening SQLite costs milliseconds; sharing one needs lock
scoping for no visible gain. The contention test is dropped with it.
**Effort:** none.

### Q59 — The desktop binary's glibc requirement on Linux (audit 2026-09-07)
**Open** (2026-09-08). `codepack-cli` is built in `debian:12`; `codepack-desktop` is built
on `ubuntu-latest` (glibc 2.39) and likely fails to start on Debian 12 (glibc 2.36). The
GUI check is `continue-on-error`, so nothing gates it.

**Recommendation: implement — build the desktop on Ubuntu 22.04.** Its glibc (2.35) is
older than Debian 12's, and it ships `libwebkit2gtk-4.1-dev`, which Tauri 2 needs. The
AppImage gets more portable too.

**How:** in `package-linux.yml` and `release.yml`, change the Linux packaging job's
`runs-on: ubuntu-latest` to `ubuntu-22.04`, check that its system-package list resolves
there, and make the `debian:12` start check of `codepack-desktop` gating (drop
`continue-on-error`). When GitHub retires that runner, build inside an `ubuntu:22.04`
container instead.
**Effort:** 1–3 hours including a CI round.

### Q60 — WebKitGTK DMABUF workaround and Linux fonts (audit 2026-09-07, L-7/L-8)
**Open** (2026-09-08). The blank-window workaround (`WEBKIT_DISABLE_DMABUF_RENDERER=1`) is
documented, not applied in code; Linux fonts and the watcher under the inotify limit were
never checked in a live Linux app.

**Recommendation: one real check, then close without code.** Setting the variable at run
time needs `std::env::set_var`, which is `unsafe` under edition 2024 and forbidden outside
`codepack-system`; a re-executing wrapper is complexity for a minority of machines.

**How:** one session in an Ubuntu 24.04 virtual machine with the AppImage or `.deb`: the
window renders, fonts look right, watch mode reacts to an edit. If the blank window is
common there, set the variable in the packaged `.desktop` file's `Exec` line
(`env WEBKIT_DISABLE_DMABUF_RENDERER=1 codepack-desktop`) instead of in code.
**Effort:** about an hour, the owner's hands.

### Q61 — The project has no licence
**Open** (2026-11-29). There is no `LICENSE` file and no `license` field in any manifest.
The repository is public, but without a licence nobody may legally use, change or
redistribute the code — the opposite of the owner's intent.

**Recommendation: `MIT OR Apache-2.0`**, the Rust ecosystem's convention: compatible with
every dependency `deny.toml` admits (the MPL-2.0 exceptions are file-level copyleft and do
not bind codepack's own code), and an OSI licence, which Q48's free signing option needs.
If the owner wants improvements to stay open, `GPL-3.0-or-later` is the alternative — the
permissive dependencies are compatible with it.

**How:** add `LICENSE-MIT` and `LICENSE-APACHE` at the root (copyright line with the
owner's chosen name), `license = "MIT OR Apache-2.0"` in `[workspace.package]` with
`license.workspace = true` in each crate, `"license"` in the `package.json` files, a README
"License" section, and the licence in the Linux package metadata. The installer's
`licenseFile` stays the consent page. Run `cargo deny check` (`[licenses.private]`
already ignores unpublished crates).
**Effort:** one hour. Do it first.

### Q62 — Processes left suspended, and process-control bookkeeping
**Open** (2026-11-29, `HANDOFF.md` §7). Suspended processes are resumed on window close,
tray Quit and normal exit — but not after a crash, a forced kill, a logoff, or `SIGTERM`/
`SIGINT` on Unix; on Windows a restarted codepack then refuses to resume them. Also: a
failed suspend whose rollback fails is not recorded; "lower priority" on an already low
process undoes to normal; on Windows "resume" removes one suspension from every thread,
including one codepack did not add.

**Recommendation: implement before the next release** — the one item here that can leave a
user's machine in a bad state.

**How:**
1. A journal `suspended.json` in `AppPaths::data_dir()` — entries of pid, process start
   time, name, and the UTC moment — written atomically (`.partial` + rename) on every
   suspend, resume and failed rollback.
2. At startup, for each entry whose process still exists with the same start time, offer
   "N processes were left suspended — Resume all" (or resume directly), always through
   `VerifiedTarget`, so a reused PID is never touched; drop stale entries.
3. Unix signals: run the existing exit path on `SIGTERM`/`SIGINT`/`SIGHUP` via
   `signal-hook` (MIT/Apache-2.0, maintained, no `unsafe` in codepack's code) — or rely on
   the journal alone and skip the dependency.
4. Store the original priority on "lower" and restore exactly that.
5. Say in the consent text and README that a Windows resume is per thread.

Tests: the journal round trip, a stale entry skipped (different start time), and a resume
after restart against a throwaway process (the harness from `cd44124`).
**Effort:** about a day.

### Q63 — Which processes are protected
**Open** (2026-11-29). `crates/codepack-system/src/protection.rs` protects reserved PIDs and
lists of critical names (Windows includes `explorer.exe`, `dwm.exe`, `csrss.exe`; Linux
`systemd`, `dbus-*`, `Xorg`, `gnome-shell`, `kwin*`; macOS `launchd`, `kernel_task`,
`WindowServer`, `loginwindow`). Still actionable: other desktop-session processes — macOS
`Finder`, `Dock`, `SystemUIServer`; Linux `plasmashell`, `Xwayland`, `pipewire`,
`wireplumber`, `pulseaudio`, `gdm`/`sddm`/`lightdm`, `systemd-logind`. When codepack runs
as root or administrator, most system daemons become actionable.

**Recommendation: extend the lists, and disable actions when elevated.** Killing a session
process logs the user out or blanks the screen; an elevated codepack should not be a
process killer for the whole machine.

**How:** add the names above to the per-OS lists (the existing per-name tests cover them
automatically). When the process is elevated (`geteuid() == 0` on Unix — already read in
`linux/host.rs` and `macos/processes.rs`; an elevated token on Windows), refuse every
action with the reason "codepack is running as administrator; process actions are off",
leaving the lists readable. A test with an injected "elevated" flag.
**Effort:** 2–4 hours.

### Q64 — The clipboard copy is redacted even in `full` mode
**Open** (2026-11-29). `copy_single_file` always redacts; the single-file export written to
a file in `full` mode does not.

**Recommendation: close — keep the asymmetry and say so.** Clipboard content leaves
codepack's control (clipboard history, cloud clipboard sync, any application reading it),
so always redacting it is the safe side.

**How:** the copy button's tooltip in both interface languages and one README sentence:
"The clipboard copy is always redacted."
**Effort:** 30 minutes.

### Q65 — "Since the last export" misses runs recorded by the CLI
**Open** (2026-11-29). The desktop records and looks up history under `\\?\C:\...` on
Windows, the CLI under `C:\...`, so the desktop's `last_export` scope does not see CLI
runs. This breaks the 2026-08-06 rule that paths are never compared as strings.

**Recommendation: implement — one history key for both front ends.**

**How:** a pure function in `codepack-core` that turns a canonical path into its history key
(on Windows strip `\\?\`, and turn `\\?\UNC\` into `\\`; elsewhere unchanged), used
wherever a project path is recorded or looked up, in both front ends. For rows already
written, the lookup accepts both spellings — no migration needed. Tests on path strings,
so they run on every platform.
**Effort:** 2–3 hours.

### Q66 — Autostart command redaction lives in the desktop shell
**Open** (2026-11-29). `apps/desktop/src-tauri/src/commands/autostart/redact.rs` redacts
autostart command lines; redaction logic belongs in `codepack-security`, the single
redaction path, where the CLI could reuse it.

**Recommendation: move it.**

**How:** a `codepack-security` function (built on `redact::find_redaction_spans` where it
fits) with the existing tests moved beside it; the desktop command calls it. The
report-redaction gate is unaffected.
**Effort:** 1–2 hours.

### Q67 — Unverified points left by the post-2.2.0 work
**Open** (2026-11-29, `HANDOFF.md` §7).

1. **`.7z` made by 7-Zip itself is untested** (only codepack's own), and a folder entry
   inside a solid block may be refused → add small fixtures made by 7-Zip (Windows) and
   p7zip (Linux) to `codepack-archive`'s test data; fix what they expose.
2. **The 7z memory cap reads `sevenz-rust2`'s `Debug` output** → use a public API if the
   crate has one; otherwise add a test that fails loudly when that output changes, so an
   upgrade cannot silently disable a decompression-bomb guard. Priority: security.
3. **The `codepack-reports` timing flake**
   (`writes_txt_json_and_sarif_matching_codepack_security_own_writers`: two timestamps in
   different seconds) → build both sides from one injected timestamp, or normalize that
   field before comparing. Never retry it to green.
4. **Disk:** Maven `target` is not classified as reclaimable → classify `target` beside a
   `pom.xml`. A link chosen as the scan root is refused → accept, say so in the interface.
5. **The frontend bundle is above 500 kB** → `React.lazy` per module so Vite splits the
   chunks; for an app loaded from disk, raising `build.chunkSizeWarningLimit` is also fine.
6. **Network traffic per process** needs administrator rights → accept; the interface shows
   connection counts.

**Recommendation:** do 1, 2 and 3 (correctness, security, honest tests); 4 and 5 are
optional; close 6 as accepted.
**Effort:** about a day for 1–3.

---

## Closed questions

One line per question; the full reasoning is in the decisions log above and in this file's
git history.

- **Q5** — Name `codepack`: decided, final (2026-07-25).
- **Q6** — `.codepack.toml`: decided (2026-07-25); TOML, all fields optional, an unknown key
  is an error; lives in `codepack-core::config::project`.
- **Q7** — Classification deduplicated into `codepack-core::classify`: done (2026-07-25).
- **Q8** — Legacy profiles file ported to `codepack-core::profiles`: done (2026-07-25).
- **Q9** — `base..target` diff: done (2026-07-25).
- **Q10** — Retention: `Config::history_keep_last_n`, default 50: done (2026-07-25).
- **Q11** — Model limits from a file: done (2026-07-25).
- **Q13** — Cancellation inside each report's loop: not needed, accepted deviation
  (2026-07-25).
- **Q15** — AWS secret by context: done (2026-07-25).
- **Q16** — I3 leak with a separator inside the secret: done (2026-07-25).
- **Q18** — Short passwords inside URLs: found by position, done (2026-07-27).
- **Q21** — Gate failing on Unix: fixed (2026-09-06).
- **Q23** — Root-relative ignore entries: done (2026-07-26).
- **Q25** — `scan --fail-on <severity>`: done (2026-08-06).
- **Q32** — Archive format is a choice, ZIP by default: decided (2026-07-30); the
  compression-level leftover is folded into Q30.
- **Q37** — MCP cancellation: **done 2026-09-05** (`169316a`). A tool call runs on a worker
  thread while the loop keeps reading; `notifications/cancelled` naming that request trips
  its token; MCP resources serve the bundle the export produced. The 2026-11-28
  condensation left it marked open by mistake.
- **Q39** — Redacting copied file content: decided no (2026-09-06).
- **Q40** — Absolute paths in artifacts: off by default, done (2026-09-06).
- **Q41** — The API half of `codepack-ai`: superseded; `codepack-ai-api` is an ordinary
  workspace member (2026-09-12).
- **Q42** — Settings import/export: done (2026-09-06).
- **Q44** — Installer duplicated at the repository root: **superseded 2026-11-29** — no
  binaries in the repository.
- **Q46** — 7z write-only: **superseded 2026-11-29** — 7z and RAR bundles are readable.
- **Q50** — Russian header in `03_text_dump.txt`: done (2026-09-07).
- **Q52** — Documentation in English: decided (2026-11-28).
- **Q53** — `unsafe` in `codepack-system`: decided (2026-11-28); its scope beyond
  read-only lists was widened on 2026-11-29.
- **Q54** — RAR through RARLAB's tool: decided (2026-11-28); the read-back limit was lifted
  on 2026-11-29.
- **Q55** — Single-file export: decided (2026-11-28), extended 2026-11-29.
- **Q56** — Desktop as the default save location: decided (2026-11-28).
- **Q57** — Module system and React frontend: decided (2026-11-28); five modules and
  process control since 2026-11-29.

---

An open question does not block work unless a stage touches it. If it does — ask the
owner rather than choosing silently.
