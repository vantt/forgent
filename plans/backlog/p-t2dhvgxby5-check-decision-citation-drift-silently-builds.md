---
id: p-t2dhvgxby5
title: "`check-decision-citation-drift` silently builds Rust into the default output dir (test, priority low; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)"
status: done
priority: P3
area: unplaced
created: 2026-11-17
---

# Why

`scripts/check-decision-citation-drift.mjs` calls `ensureAddonForScript()`, which compiles the addon with cargo into the checkout's default output dir when `CARGO_TARGET_DIR` is unset, with no message; in a fresh worktree this is a long, unannounced build on the shared disk (friction `cargo-output-dir-unset`, 2026-11-17).

# Done when

The script says when it builds and where, and honours the same output-dir rule as `npm run fgos:dev`; a run in a fresh worktree prints the build line before compiling.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-1134-tiers-0-8-late-rows phase 9, landed at e9eb44b4d7 (2026-12-04). `ensureAddonForScript` prints one `git-addon: building the addon and host for <cwd>` line on stderr before a build and nothing when it reuses a staged addon, and the checkout's `CARGO_TARGET_DIR` rule (`scripts/lib/git-addon-stage.mjs:121,130`) is unchanged, so the build says it is happening and stays in the target the dev door uses. Proof `a script prints one build line before it builds the addon and none when it reuses it`.
