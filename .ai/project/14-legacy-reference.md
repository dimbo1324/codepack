# Legacy Reference: The Previous Python Implementation

<!-- tier: extended -->

> **Essence.** The legacy archive (recovered from git history, not in the tree) is the behavioral reference for exact constants, artifact formats, and ambiguous behavior — consult it, never copy its Python architecture into Rust.

The previous product version (Project Exporter Desktop 1.0.1, Python + PySide6,
Windows-only) is preserved in git history as `docs/__arch__/codepack-main.zip`. The file was removed
from the working tree on 2026-11-29 (owner decision); history keeps it, and it is
recovered into a temporary directory outside the repository:

```bash
git show "$(git log -1 --diff-filter=D --format=%H -- docs/__arch__/codepack-main.zip)^:docs/__arch__/codepack-main.zip" > "$TMP/legacy.zip"
```

(`a6ba63d` is the last commit that still carried it: `git show a6ba63d:docs/__arch__/codepack-main.zip`.)
`cargo xtask golden` does this itself.

It is a **behavioral reference, not a code model**. The new implementation must
reproduce its results, never its structure.

## When to consult the archive

- You need exact constant values: extension sets, sensitive names and suffixes, ignored
  directory lists, safety-mode rules.
- You need an exact artifact format: `manifest.json`, `PROJECT_PROFILE.json`, SARIF,
  report section names and ordering.
- Behavior is ambiguous and `docs/__arch__/BLUEPRINT.md` does not answer it decisively.
- You need a golden reference for a parity test.

## How to work with it

1. Look in `docs/__arch__/BLUEPRINT.md` first — it documents the legacy logic in full. The archive is
   for when literal precision is required.
2. Recover and extract into a **temporary directory outside the repository**. Never extract into the
   working tree and never commit extracted content.
3. Take facts only: values, formats, step ordering.
4. Do not carry the Python architecture into Rust. Layering and module organization are
   defined by `docs/__arch__/ROADMAP.md` and the domain rules module.

## Where things lived in the legacy version

| What you need | File in the archive |
|---|---|
| Constants, extension sets, sensitive names | `src/project_exporter_desktop/constants.py` |
| Configuration fields and normalization | `config.py` |
| Export pipeline | `services/exporter.py` |
| Safety modes | `services/export_policy.py` |
| Secret redaction | `utils/text_utils.py` |
| Security scanner | `reports/insights/security.py` |
| Stack detection | `services/stack_detector.py` |
| Differential export | `services/diff_service.py` |
| Archiving and splitting | `services/archive_service.py` |
| Report catalog | `reports/insights/orchestrator.py` |
| Token estimation | `utils/token_counter.py` |

## What not to carry over

- Known weaknesses: keyword-only secret detection is strengthened in stage S3, flat JSON
  storage becomes SQLite in S5, Windows-specific assumptions are removed.
- Russian interface strings go through the new localization system. Only strings that
  are part of an artifact format contract are preserved verbatim.
