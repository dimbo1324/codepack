# codepack

**Turn a source folder into a clean, safe snapshot you can hand to anyone.**

Point it at a project and it produces an archive plus a set of reports fit to give to a
colleague, a new joiner, a non-technical stakeholder, or a language model. The point is
not compression — it is **not leaking your secrets** when a project leaves your machine:
API keys, tokens, passwords, `.env` files.

Everything runs **locally**. Nothing is uploaded, ever.

---

## Contents

- [What you get](#what-you-get)
- [Install](#install)
- [Quick start](#quick-start)
- [Commands](#commands)
- [Where output goes](#where-output-goes)
- [What gets excluded](#what-gets-excluded)
- [Archive formats](#archive-formats)
- [The whole project in one file](#the-whole-project-in-one-file)
- [Sterile copy](#sterile-copy)
- [The System module](#the-system-module)
- [Hand a bundle to a local agent](#hand-a-bundle-to-a-local-agent)
- [Ask a model directly](#ask-a-model-directly)
- [Let an agent ask for itself (MCP)](#let-an-agent-ask-for-itself-mcp)
- [Scanning git history](#scanning-git-history)
- [Labelled redaction](#labelled-redaction)
- [Pre-commit use](#pre-commit-use)
- [In CI](#in-ci)
- [Logs](#logs)
- [Guarantees](#guarantees)
- [Documentation](#documentation)
- [Developing](#developing)
- [Changelog](CHANGELOG.md)

---

## What you get

Two ways to use it, both over the same engine — neither is a wrapper around the other.

**Desktop app.** A set of modules you switch between from the top bar, each laid out as a
horizontal row of cards. **Pack** is the export product: pick a project, adjust settings
and safety, review a preview tree where you can override what goes in and what stays out,
watch the run, and open the result, history and analytics. **System** shows the processes
running on this computer and the ports they occupy. Dark and light monochrome themes, each
module with its own slight tint, folder watching, and a tray icon.

It opens at a size your monitor can actually show, and picks its interface scale to suit
it — on a small or heavily scaled display that means starting zoomed out rather than
cramped. Change it with `Ctrl` `+`, `Ctrl` `-`, `Ctrl` and the mouse wheel, or the readout
in the status bar; `Ctrl` `0` hands it back to the monitor. Whatever you choose is
remembered, and a different monitor is measured afresh rather than inheriting a scale that
suited the old one.

**Command line** — the `codepack` binary. Fifteen commands plus the MCP server, a stable
exit-code contract, and `--json` on everything.

**MCP server** — `codepack mcp`, for a coding agent rather than a person. Same engine,
same answers, spoken over a pipe.

A finished export contains the selected source files, a directory structure report, git
history and optionally a patch, a full text dump, roughly thirty analysis reports, an
`AI_CONTEXT` folder written for a language model, a security scan (including SARIF), and
a manifest describing all of it.

> **Screenshots.** Not included yet: capturing a window on Windows grabs whatever is on top
> of that screen region, which risks putting unrelated private content into a public
> repository.

## Install

**Current release: 2.2.0** (2026-11-29). See [CHANGELOG.md](CHANGELOG.md).

**Windows.** Download [setup.exe](setup.exe) — the version and checksum currently
published under that name are in [SETUP.txt](SETUP.txt) — and run it. It installs for
the current user; no administrator rights needed. Before anything is installed, the
installer shows a consent page that the computer's owner must accept.

Verify the file before running it (PowerShell), and compare against `SETUP.txt`:

```powershell
Get-FileHash .\setup.exe -Algorithm SHA256
```

It is unsigned: SmartScreen will warn about an unknown publisher until code signing is
in place. `setup.exe` at the repository root is a duplicate of the same NSIS installer
`cargo xtask package` produces below, kept under a permanent name so it can be downloaded
from GitHub directly.

**If your antivirus flags it.** An unsigned installer from a small publisher sometimes
trips heuristic scanners. codepack does not use executable packers, its binaries and
installer carry version metadata, and every build publishes its checksums — compare the
hash with `SETUP.txt` or the Release's `SHA256SUMS.txt` before trusting a warning either
way. Code signing, which removes most of these warnings, is still to come.

**Linux**, and **building from source on any platform**:

```bash
cargo xtask package
```

On Windows this produces the same NSIS `.exe` published above; on Linux, `.deb`, `.rpm`
and an `.AppImage`. Each lands under its own `target/release/bundle/<format>/`, with a
`SHA256SUMS.txt` beside it. Verify the download before running it:

```bash
sha256sum -c SHA256SUMS.txt
```

None of these are signed: on Windows, SmartScreen warns about an unknown publisher; on
Linux, there is no GPG signature on the `.deb`/`.rpm` yet. A checksum proves the file
arrived intact, not who made it, and only a signature says the second thing. Signing,
notarisation and auto-update are not done.

Every tagged version is also published as a
[GitHub Release](https://github.com/dimbo1324/codepack/releases), built by
[`release.yml`](.github/workflows/release.yml) rather than on anyone's own machine, with
each file carrying a build-provenance attestation
(`actions/attest-build-provenance`) — verifiable proof of which workflow run and which
commit produced it, which a checksum alone cannot give. `setup.exe` at the repository
root always tracks the latest one; a Release is how to get an older version, or to check
that provenance yourself.

There is no macOS bundle yet — the code, the tests and the quality gate run there too,
but `tauri.conf.json` names no `dmg` target (stage S14).

The `.deb` and `.rpm` also install the CLI at `/usr/bin/codepack`, its man page
(`man codepack`), and completions for bash, zsh and fish — everything the Quick start
below runs. The NSIS installer and the AppImage do not; on Windows, macOS, or from the
AppImage, build the CLI separately:

```bash
cargo build --release -p codepack-cli
```

**If the window opens blank on Linux** (white or black, with the process otherwise
running), this is a known WebKitGTK defect: the DMABUF renderer it has enabled since
2.42 fails to draw on a noticeable share of configurations — proprietary NVIDIA drivers
and some Wayland sessions and virtual machines most often — and it is the single most
common Linux complaint about Tauri v2 applications in general, not something specific to
this one. Work around it by setting one of these before launching, whichever your
WebKitGTK build responds to:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 codepack-desktop
# or, on older builds:
WEBKIT_DISABLE_COMPOSITING_MODE=1 codepack-desktop
```

codepack does not set this for you: on an unaffected system DMABUF draws noticeably
faster, and disabling it for everyone to help a fraction would be a bad trade.

## Quick start

See what an export would include, without writing anything:

```bash
codepack preview .
```

Then produce the bundle:

```bash
codepack export . --preset "Claude Code" --out ../out
```

Six presets ship: `Claude Code`, `ChatGPT`, `Code Review`, `Security Audit`, an onboarding
preset (its name is kept verbatim from the previous, Russian-language version — an unknown
`--preset` value prints the exact list), and `PR Review`, which narrows the export to
uncommitted changes for discussing one pull request rather than a whole project.

A token budget can be a number or a **model name**, resolved through a built-in table you
can extend with your own file — no rebuild needed:

```bash
codepack export . --budget Claude
codepack export . --budget 200k
```

If a file is missing from the bundle and you cannot see why:

```bash
codepack explain src/main.rs
```

It answers with one of four verdicts — included, excluded (naming the rule), not in the
diff selection, or not planned at all (naming the skipped directory) — and all four are a
success, because "it was excluded, here is why" is the explanation working.

## Commands

| Command | What it does |
|---|---|
| `export` | The full pipeline: plan → copy → structure → git → text dump → analytics → manifest → archive |
| `preview` | What an export would include. Writes **nothing** |
| `scan` | Find secrets and risky code. `--staged` is the pre-commit mode |
| `verify` | Re-scan a bundle that already exists — the only check its recipient can run |
| `explain <file>` | Why one file did or did not make it into the export |
| `onefile <project>` | The whole project's readable source in one Markdown or text file |
| `sanitize` | Sterile copy: code with comments stripped and reformatted, optionally archived |
| `handoff <bundle>` | Point a coding agent on this machine at a finished bundle |
| `ask <bundle>` | Ask a model about a bundle. **The only command that uses the network**, and only when you have switched the integration on |
| `key set\|status\|clear` | The API key, in your OS credential store. Read from stdin, never from a flag |
| `init --hook` | Install the pre-commit hook into this project |
| `settings export\|import` | Move one configuration between machines, so a team exports alike |
| `mcp` | Serve the Model Context Protocol on stdin/stdout, for a coding agent |
| `history` | Previous runs |
| `doctor` | Environment diagnostics |
| `completions <shell>` | A shell completion script |

**Exit codes are a contract** you can build a pipeline on: `0` success, `1` error,
`2` bad arguments, `3` critical secrets found. A real failure always outranks "secrets
found" — a run that broke never reports `3`, because that would tell your pipeline the
scan result can be trusted when it cannot.

**`--json`** works on every command. It carries a schema version, goes only to stdout, and
leaves progress and errors on stderr, so `codepack export --json | jq` does not break on
the first log line.

## Where output goes

In the desktop app, and for `codepack onefile` without `--out`, results are saved to
**your Desktop** unless you choose another folder: the XDG desktop directory on Linux, `~/Desktop`, or the OneDrive
Desktop on Windows when that is where your Desktop lives, falling back to your home
directory. The desktop app asks the operating system for its Desktop folder first.
`codepack export` without `--out` keeps writing beside the project (its parent folder), which
suits scripts and CI where there is no Desktop. Output is never written inside the project
being exported — that is refused.

## What gets excluded

A base list of about 18 directory names — `node_modules`, `dist`, `build`, `.git`,
`venv`, `coverage`, and similarly common build/dependency artifacts — is always ignored,
ported verbatim from the previous version. `explain <path>` names the rule that excluded
any given file, and `preview` lists what an export would include before it writes
anything.

**That list matches case-insensitively on every platform, including Linux.** On Windows
and macOS this is simply correct — their file systems treat
`Build` and `build` as the same name. On Linux, where the file system is case-sensitive,
it means a project with a case-sensitive `Env/`, `Build/`, or `Dist/` directory that holds
real source rather than a dependency or an artifact loses it from every export, reported
as "excluded: build artifact" — a plausible-sounding reason that does not invite a second
look. This is a deliberate trade-off: keeping matching uniform across the three platforms
a team might work from beats an exact-on-Linux rule that would make the same project
behave differently depending on who exported it.

**There is currently no way to override this for a same-named directory.**
`.exportignore`'s `!`-negation and `.codepack.toml`'s `always_include_dirs` both rescue a
file or a directory only from a *custom* exclusion rule — base-list and detected-stack
pruning happens first, in the directory walk itself, before either mechanism is consulted
at all (matching legacy's own `should_ignore_dir(...) or is_symlink` ordering). If a
project genuinely needs a directory whose name collides with the base list, the only
present workaround is renaming it. Letting `always_include_dirs` reach past base-list
pruning would change a deliberately ordered, tested precedence rule, and is an open
question rather than something changed unasked.

## Archive formats

ZIP by default, everywhere. 7z is available when you want smaller archives, but it is
**one-directional**: `codepack verify`, `codepack handoff`, and the desktop app's own
bundle-opening screens (dashboard, project overview, onboarding, review checklist,
analytics) can all read a ZIP bundle back and none of them can read a 7z one — writing 7z
does not (yet) come with reading it back out. A 7z bundle also carries no Unix file
permissions on the files inside it, unlike ZIP. Pick 7z for a smaller file you or someone
else will extract with a general-purpose 7z tool, not for one codepack itself will need to
reopen.

**RAR** is written by RARLAB's own `rar` (or `Rar.exe`, part of WinRAR), never by codepack
itself: RAR's encoder is proprietary and the UnRAR licence forbids building one. codepack
looks for the tool in this order — the `CODEPACK_RAR` environment variable, your `PATH`,
then the standard install folders (`%ProgramFiles%\WinRAR`, `/usr/local/bin`, `/usr/bin`,
`/opt/homebrew/bin`) — and `codepack doctor` shows what it found. Without the tool, RAR is
refused before anything is written, with instructions for installing it. Like 7z, a `.rar`
bundle is one-directional: `verify`, `handoff`, the MCP server and the desktop app cannot
read it back.

```bash
codepack export . --archive-format 7z
codepack export . --archive-format rar      # needs RARLAB's rar installed
codepack sanitize --source . --archive ../clean.zip
```

For `sanitize`, the file extension picks the container; `--archive-format` overrides it.

## The whole project in one file

For pasting a project into a chat, or reading it top to bottom, `onefile` writes every
readable source file into a single document:

```bash
codepack onefile .                                  # Markdown, on your Desktop
codepack onefile . --out ../project.txt --format txt
codepack onefile . --safe-mode balanced --paths absolute
```

- **Markdown** (the default) gives each file a `` ## `path` `` heading and a fenced block
  labelled with its language; **TXT** separates files with 80-character `=` rules and a
  `FILE: path` line.
- Paths are **relative** to the project unless you ask for `--paths absolute`.
- Safety modes: `safe` (the default) leaves out every sensitive file and redacts secrets;
  `balanced` leaves out credential files and redacts secrets; `full` includes everything,
  **unredacted** — only for a file that never leaves your machine.
- Binary content is detected and skipped. The file is written to a `.partial` name and
  moved into place only when complete, and it is never written inside the project.

## Sterile copy

A standalone action, not a step of the export: it builds a copy of the project with
comments removed by real parsers (tree-sitter, never regular expressions) and the code
reformatted wherever a suitable formatter is found on your `PATH`.

```bash
codepack sanitize --source . --archive ../project-sterile.zip
```

`--out` is only needed if you also want the folder. With just `--archive`, the copy is made
in a temporary directory that cleans itself up, and one file is the whole result. You can
ask for both:

```bash
codepack sanitize --source . --out ../sterile --archive ../project-sterile.zip
```

The archive contains exactly the files this run produced, plus
`STERILE_COPY_REPORT.json`/`.md` — so whoever receives it gets the account of what was
stripped, skipped and redacted alongside the code it describes.

## The System module

The desktop app's second module, **System**, lists the processes running on this computer
and the ports in use — TCP and UDP, IPv4 and IPv6, with each socket's state and the PID and
name of the process that owns it. It is read-only: it shows, it does not stop or change
anything. The lists are read straight from the operating system (`/proc` on Linux, the
Win32 process and IP Helper interfaces on Windows, libproc on macOS), and reading them
makes no network connection of any kind.

## Hand a bundle to a local agent

Claude Code and Codex run on your machine and read your filesystem, so there is nothing to
upload:

```bash
codepack handoff ../out/myproject.zip --agent claude-code --question "Find the auth bugs"
```

It writes `AI_HANDOFF.md` into the bundle — a briefing that says where to start and warns
that the snapshot is partial by design — and prints the command to run there. A `.zip` is
unpacked beside itself first, because an agent cannot read a project inside an archive.
The desktop app offers the same thing on the Result page.

Nothing is sent anywhere and nothing is launched. This command cannot reach the network at
all — that is `ask`, below, and it is a separate, deliberate act.

## Ask a model directly

The other half of the same idea, for when the model is not on your machine. Off by
default: until you switch it on, nothing in codepack can open a connection.

```bash
codepack key set                 # reads the key from stdin, never from a flag
codepack ask ../out/myproject.zip --dry-run
codepack ask ../out/myproject.zip -q "What are the biggest risks here?"
```

`--dry-run` prints exactly what a send would include — how many context files, how large,
roughly how many tokens, and what the security scan found — and sends nothing. Run it
first. The answer from a real send is appended to `AI_ANSWER.md` inside the bundle, so it
outlives the terminal.

Three things have to be true before anything leaves:

- The integration is switched on (`ai_api_enabled`, off in a fresh installation).
- A key is in your OS credential store — Credential Manager, Keychain or Secret Service.
  Never in the settings file, which is a file you can export and share with your team.
- The bundle carries no critical security findings. If it does, the send is **refused**,
  and `--override-critical` is a separate flag you type out rather than a prompt you click
  through. The exit code for that refusal is `3`: the command worked, and what it found is
  why nothing was sent.

The key is read from stdin because an argument is visible to every other process on your
machine and lands in your shell history, and neither is something codepack can clean up
afterwards. Piping from a password manager is the intended shape:

```bash
pass show anthropic | codepack key set
```

In a terminal it will prompt instead — and tell you plainly that it cannot hide what you
type. The desktop app's settings screen has a masked field for that.

The desktop app offers the same flow on the Result page, with the send plan shown before
the button does anything.

## Let an agent ask for itself (MCP)

Handing a bundle over is a one-way gesture: the assistant reads what it was given, and
when a file is missing it can only guess why. `codepack mcp` closes that loop — it speaks
the Model Context Protocol over stdin/stdout, so an agent already running on your machine
can ask the same questions you ask at the terminal.

Point Claude Code at it:

```bash
claude mcp add codepack -- codepack mcp
```

or, for any client that reads a JSON config:

```json
{
  "mcpServers": {
    "codepack": { "command": "codepack", "args": ["mcp"] }
  }
}
```

Four tools:

| Tool | What the agent gets |
|---|---|
| `codepack_preview` | What an export would include and what it would drop, and why. Writes nothing |
| `codepack_scan` | Secrets in the working tree, in the staged changes, or anywhere in the git history |
| `codepack_explain` | Why one specific file is in or out — the question a bundle alone cannot answer |
| `codepack_export` | The full pipeline. The only tool that writes anything, and it says so |

It is **stdio, not HTTP**: no port, no network client in the binary, nothing to expose.
The tools call the same code the commands call, so an agent and a person cannot get
different answers about the same project. A tool that fails answers with the reason
rather than an error the model never sees.

## Scanning git history

Deleting a credential from a file does not remove it from the commits that carried it,
and those travel with every clone. This is the check that answers "was a secret ever
committed", which is the question rotation depends on:

```bash
codepack scan --history
codepack scan --history --since origin/main
```

Each distinct version of each file is scanned once and every finding names the commit that
introduced it, with the full timestamp. Two limits keep the walk bounded — 500 commits by
default (`--max-commits 0` for all of them) and 8 MB per file version — and **both are
reported**, because a clean result over part of a history is not a clean history.

## Labelled redaction

By default every secret is replaced with the same `<REDACTED>`, so a reader cannot tell
whether two redacted values are one credential or two. Turn labels on and each distinct
secret gets a stable name instead:

```toml
# .codepack.toml
redaction_labels = true
```

```text
api.py:    api_key = <REDACTED:s1>
worker.py: token: <REDACTED:s1>      ← the same credential
worker.py: password = <REDACTED:s2>  ← a different one
```

The label is a position in a list, never derived from the value: a hash would let anyone
holding the bundle confirm a guessed password, and the value never leaves the redactor.
Labels are per-bundle, and off by default, so an existing configuration produces exactly
what it always did.

## Pre-commit use

```bash
codepack init --hook
```

That installs a hook running `codepack scan --staged` on every commit. It honours
`core.hooksPath`, refuses to overwrite a hook it did not write (`--force` overrides), and
— if `codepack` is not installed on the machine running it — says so loudly on stderr and
lets the commit through rather than blocking a colleague over a tool they never chose.

```bash
codepack scan --staged
```

This reads content **from the git index**, not from your working tree — a commit is built
from the index, and the two diverge the moment a staged file is edited again.

Findings you have reviewed and accepted go in a `.codepack-allow` file beside the project.
The fingerprint is computed from the rule, the file, and the **already-redacted** message —
the secret itself is never an input. Suppressed findings are still counted and printed, so
they never disappear silently.

By default a commit is blocked only by a `critical` finding, which is the published
contract. Raise it when you want to:

```bash
codepack scan --staged --fail-on high
```

## In CI

`scan` writes SARIF 2.1.0, so findings can become code-scanning alerts:

```bash
codepack scan --sarif codepack.sarif
```

There is a ready-made GitHub Action in this repository:

```yaml
permissions:
  contents: read # this job only reads the checkout; it does not need more

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@fbc6f3992d24b796d5a048ff273f7fcc4a7b6c09 # v5.1.0
        with:
          fetch-depth: 0 # only needed for history scanning
          persist-credentials: false
      - uses: dimbo1324/codepack@e782e85 # pin to a commit, not a moving branch
        with:
          history: "true"
          since: ${{ github.event.pull_request.base.ref }}
          fail-on: critical
      - uses: github/codeql-action/upload-sarif@v3
        if: always()
        with:
          sarif_file: codepack.sarif
```

The action builds codepack from source on the runner: there are no signed release
binaries yet, and downloading an unsigned one would be the very thing this tool argues
against. Pin every third-party action by commit SHA, not a moving tag (`@main`, `@v4`) —
whoever owns that action's repository can repoint a tag at any time, and the next run
would execute different code with access to the checkout and the job's token.
`permissions: contents: read` keeps that token from carrying
more access than a read-only scan ever needs, in case one of those actions is ever
compromised.

## Logs

Every run — from either the CLI or the desktop app — writes to a daily log file, kept
alongside a separate `codepack-panics.log` that a crash writes to directly:

| Platform | Directory |
|---|---|
| Windows | `%LOCALAPPDATA%\codepack\logs\` |
| macOS | `~/Library/Logs/codepack/` |
| Linux | `$XDG_STATE_HOME/codepack/` (usually `~/.local/state/codepack/`) |

Lines are `INFO`/`WARN`/`ERROR` by default. Set `CODEPACK_LOG=debug` to also capture
`DEBUG` lines (per-file copy decisions, mainly) for one invocation, or turn on "Verbose
activity log" in the desktop app's settings to keep it on. Files rotate past 50 MB, and
old ones are deleted after 14 days or once the directory passes 200 MB — whichever
comes first. Every line is redacted the same way a report is: a secret that would not
survive into `03_text_dump.txt` will not survive into a log line either.

To attach the log to a bug report without also handing over your username or folder
layout:

```bash
codepack doctor --collect-logs ./codepack-logs
```

This copies every file in the log directory into `./codepack-logs`, with your home
directory replaced by `<home>` in every line first.

## Guarantees

These are held by tests, not by promises in this file:

- **Privacy is absolute, with one door you open yourself.** Exactly one crate may reach
  the network — the `ask` command's — and only the two front ends may even depend on it, so
  no export can carry a request underneath itself. A quality-gate step reads every manifest
  and fails the build if either rule is broken. On a fresh installation the door is shut:
  `ask` refuses before it reads your bundle or touches your key.
- **The source is immutable.** An export never writes inside the folder it reads — refused
  by the engine both front ends go through, before anything is created on disk.
- **Secrets never reach what codepack writes.** Not a report, a log, the history, the
  database, an error message, or the text dump — never in the clear.
- **Bundles do not name your machine.** `source_root` and the paths beside it carry the
  project's name, not `C:\Users\<you>\...`, so a bundle handed to somebody else discloses
  neither your account name nor the shape of your working directories. Turn
  `disclose_absolute_paths` on if you would rather have the real paths in your own
  bundles.
- **Copied source files are included unchanged.** An export copies the files it selects
  byte for byte rather than rewriting them, so what keeps a credential out of the archive
  is the *selection*: safe mode excludes `.env` files, key material and similarly named
  files. A live key inside an ordinary source file travels with that file — read the
  security report and the preview before handing a bundle to someone.
- **Byte figures are preserved.** Token counts were added alongside, not instead.
- **Symlinks are never followed** — while walking, while copying, and while reading a
  bundle back — and extraction is path-traversal safe and bounded in size, depth and
  member count.

The full registry, with the reasoning behind each one, is in
[docs/architecture/invariants.md](docs/architecture/invariants.md).

## Documentation

| Document | What it answers |
|---|---|
| [docs/architecture/overview.md](docs/architecture/overview.md) | What is actually built, and how the pieces fit |
| [docs/architecture/invariants.md](docs/architecture/invariants.md) | What must never break, and why |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each release |
| [SETUP.txt](SETUP.txt) | Version, build time, commit and checksum of the published `setup.exe` |

## Developing

```bash
python dev_tools_scripts_runner.py list   # the catalogue of routine jobs
cargo xtask gate                          # the full quality gate
cargo xtask fmt                           # format Rust and the frontend
pnpm desktop:dev                          # run the app with hot reload
```

`cargo xtask gate` is the check that must pass: formatting, clippy with warnings denied,
tests, dependency audit, frontend format/typecheck/lint and its vitest suite, the
dev-script suite, agent-rule sync, report redaction, network isolation, and the installer
artifact check. The desktop frontend is React 19 + TypeScript + Vite + Tailwind CSS v4.

Targets **Windows 10/11, macOS and Linux** — the gate runs on all three. `cargo xtask
package` produces an NSIS `.exe` on Windows and `.deb`/`.rpm`/`.AppImage` on Linux; there
is no macOS bundle yet.
