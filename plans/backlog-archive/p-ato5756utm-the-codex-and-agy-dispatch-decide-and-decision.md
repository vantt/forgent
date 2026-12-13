---
id: p-ato5756utm
title: The Codex and agy `dispatch-decide` and `decision-question` hook registrations still fail every Agent call when the project shim is gone (Packaging, priority low)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

Claude Code's two registrations now start with `[ -x "$S" ] || exit 0` (`claudeGuardedHookCommand` in `src/setup/agent-hooks.mjs`), so a project whose `.fgos/installation` was removed by hand or by `fgctl uninstall` lets the call through. The Codex rows (`'<shim>' hook dispatch-decide`, `hook decision-question`) and the agy rows (`--format=agy`) in the same table stay bare; the delete guard on both already uses the wrapped `/bin/sh -c '...' sh <shim>` form. Not done with the Claude change because the audit scoped it to Claude Code and the mailbox row comment records that wrapping changes the process topology a hook sees. Measure first that the verdict and exit code of each kind still reach Codex and agy through the wrapper (agy's missing-shim answer is `{"decision":"allow"}`, as the delete guard prints), then guard the four rows, extend `scripts/check-hook-registrations-guarded.mjs` to `.codex/hooks.json` and `.agents/hooks.json`, and keep `commandIsKind` recognising the old bare form so `fgos doctor --fix` replaces it in place.

# Done when

A project without its shim never fails an agent call on any of the three agent CLIs, and one test proves it per CLI.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 1, landed at e270e712b5 with the follow-up e58a33ec67 (2026-12-04). Every Codex and agy row is built by the guarded builder the Claude rows use (`wrapped_shim_hook`), so a missing shim lets the call through and agy still answers its allow JSON; proof `every_hook_row_runs_from_any_directory_reaches_the_shim_and_lets_the_call_through_when_the_shim_is_missing` and `a_codex_or_agy_guard_passes_the_shims_exit_code_through`. An earlier bare form is still recognised as ours and replaced in place.
