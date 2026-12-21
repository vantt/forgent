---
id: p-bkjq7nledj
title: docs/how-to/produce-failing-test-first-proof-for-an-iron-law-gated-diff.md and…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

docs/how-to/produce-failing-test-first-proof-for-an-iron-law-gated-diff.md and fgos-coding-implement's own verify-commit-and-iron-law.md reference doc both document the Iron-Law classification recipe as `listWork('.fgos')` — a bare relative path assumed to resolve from the main checkout's cwd. Confirmed live 2026-08-21 driving tsk-3hks: after an out-of-process worker committed its change and returned, the driver (this session) ran that exact documented recipe from the item's own linked worktree — the natural location a driver sits in immediately after out-of-process dispatch returns, since the worker committed there. Worktrees never carry their own `.fgos/` (ADR0020), so `listWork('.fgos')` silently returned an empty view (`{work: {}}`, no error, no warning) instead of the real store. The immediate symptom was not an obvious "wrong directory" message but a confusing downstream crash two calls later: `TypeError: Cannot read properties of undefined (reading 'id')` inside `changedFiles` (src/runner/merge.mjs:219), because `listWork(...).work[itemId]` silently resolved to `undefined`. In a session already primed by a real same-day events.jsonl data-loss incident (tsk-1vc), this read as a second possible data-loss event for several minutes before being traced back to a plain wrong-cwd mistake — real, costly confusion for something that is actually just a wrong path.

Even passing an absolute repo-root path (`listWork('/home/vantt/projects/forgentX')` instead of the `.fgos` subdirectory) reproduces the same silent-empty-result failure, because `paths(dir)` (src/state/store.mjs) joins `dir` directly with `events.jsonl`/`state.json` rather than resolving a `.fgos` subdirectory itself -- so the exact-right argument shape is `.fgos`-suffixed dir, which is easy to get wrong copying the documented one-liner into a session that is not sitting in the main checkout.

Proposed fix directions (for planning to size, not decided here): (a) the documented recipe should resolve an absolute main-checkout `.fgos` path explicitly (e.g. via `git rev-parse --path-format=absolute --git-common-dir`, the same resolution every other skill in this repo already uses) instead of a bare relative `.fgos` string that only works from one specific cwd; (b) `listWork`/`paths()` could fail loudly (throw, or return a discoverable error) when the resolved `events.jsonl` path does not exist at all, rather than silently returning an empty view indistinguishable from "the store genuinely has zero items" -- the CLI layer already has this problem solved (fgos list --dir errors clearly on a bad path), only the documented direct-import recipe lacks it. Related, not duplicated: tsk-3ys (open -- the worker prompt never mentions Iron Law at all, which is the deeper reason a driver ends up needing this exact retroactive-scramble recipe in the first place; today's session hit both gaps in the same drive and left evidence on tsk-3ys too), tsk-2ew (done -- fixed the analogous silent-empty-from-worktree failure for plugin-skill CLI wrappers via missing --dir, a different code path than this doc-recipe's direct import, so not the same fix surface).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-ri8
old status: blocked
kind: bug
deps: none
refs: none
