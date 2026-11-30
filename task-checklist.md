# Task Checklist

**Task:** Recheck the whole project against the GitHub CI failures the owner collected
(`oshibki_ci/`, local only, never committed, deleted at the end), fix every real defect,
give every operating system a stable direct download link from the README, and publish
release 2.3.1.

**Date:** 2026-11-30
**Branch:** `fix/release-2.3.1-downloads`

Owner instruction, 2026-11-30: no errors anywhere in the project; any change ships as the
current version plus one (2.3.1); installers for every OS registered with the release and
reachable straight from the README (for example the `.exe` on Windows); run every test;
do not commit `oshibki_ci/` and delete it afterwards.

## Preparation

- [ ] Orientation: git state, release v2.3.0 assets, every CI run on `main`
- [ ] Each failure in `oshibki_ci/` classified: code defect or infrastructure

## Implementation

- [ ] Real defects fixed; infrastructure failures hardened where the workflow can help
- [ ] Release publishes installers under stable names as well, for `latest/download` links
- [ ] README: a download table with a direct link per operating system
- [ ] Version 2.3.1 in every manifest, README, CHANGELOG, overview, ROADMAP

## Verification

- [ ] `cargo xtask gate` full and green locally
- [ ] Every workflow green on `main` after the push
- [ ] Release v2.3.1 published with every installer and every stable link resolving

## Completion

- [ ] Merged into `main` fast-forward, pushed, tagged `v2.3.1`
- [ ] Task branch deleted; `oshibki_ci/` deleted
- [ ] Final report
