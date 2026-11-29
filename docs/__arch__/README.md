# codepack — internal documents

The index of the documents that hold **the project's state** — what must survive the loss
of any chat and the switch to any model. Everything here is internal (for whoever builds
codepack) and, like every document in the repository, written in English (owner decision
2026-11-28, Q52). Nothing a user reads links here.

## Internal documents (`docs/__arch__/`)

| File | Answers |
|---|---|
| [`BLUEPRINT.md`](BLUEPRINT.md) | What the product is: logic, formats, algorithms |
| [`ROADMAP.md`](ROADMAP.md) | What is built, in what order, and what is done |
| [`open-questions.md`](open-questions.md) | Owner decisions and open questions (stable IDs `Q1`…) |

The legacy Python implementation (`docs/__arch__/codepack-main.zip`) was removed from the tree on 2026-11-29 and lives in git history. It is consulted per `.ai/project/14-legacy-reference.md` and the
`legacy-lookup` skill: recover it from history and extract it only into a temporary directory outside the repository.

The two external audits (2026-09-05 and 2026-09-07) were resolved in full and their texts
deleted (2026-09-08 and 2026-11-28); what each changed is in `ROADMAP.md` §10–§11, and
everything still open from them is a question in `open-questions.md`.

## At the repository root

| File | Answers |
|---|---|
| `AGENTS.md` | Rules for AI agents (generated from `.ai/`) |
| `CLAUDE.md` | The Claude Code entry point |
| `task-checklist.md` | The current or last task |

## External documents (for users of the product)

| File | Answers |
|---|---|
| `README.md` (root) | What it is, how to install and use it — the hub |
| `CHANGELOG.md` (root) | What changed in each release |
| `docs/architecture/overview.md` | What is **actually** built in the code right now |
| `docs/architecture/invariants.md` | What must never break |

## The freshness rule

When the plan, a state document and the code disagree, **the code is the fact and the plan
is the intent**. The mismatch is fixed in the same task or reported explicitly. Stale
documentation is worse than none.
