# Phase 08: Lazy review and sweep runbook

Row: p-ma642qgxb6. Capability: `docs:write`. Decisions: D3, D4, D5.

## Inputs

- Phase 02's `--proposed`, `--accept`, `--remove` and the proposed list in `backlog show`; phase 05's `query suggest`.
- Phase 03's decision on the judging pass.
- `core/skills/fgos-supervisor/SKILL.md` (admit), `core/skills/fgos-lead/SKILL.md` (claim).
- `fgos dispatch decide --for judge` (today `unavailable`: the pass runs inline).

## Footprint

`core/skills/fgos-lead/SKILL.md`, `core/skills/fgos-supervisor/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`
(regenerated), `plans/261220-1731-backlog-meaning-graph/reports/sweep-runbook.md`.

## Steps

1. Supervisor skill, admit step: read `fgos backlog show` of each source row; for each proposed edge keep
   (`fgos backlog link <row> --accept --<relation> <id>`) or drop (`--remove`), with one line of why in `--evidence`.
   A stale proposal is re-read before it is kept.
2. Lead skill, claim step: the same for the plan's rows not already decided at admit.
3. Supervisor skill, sweep section (after a release that carries this plan): run `fgos backlog query suggest`; write
   non-blocking `related` edges held, with `--evidence`; write every blocking candidate only with `--proposed`; run
   `fgos backlog query health` before and after; record both in a sweep report in this plan's `reports/`. Never write
   a blocking edge without `--proposed`.
4. Judging pass, only if phase 03 said so: candidates are the suggest list plus the near search's top-k for each open
   row; `fgos dispatch decide --for judge` first, inline if `unavailable`; a pair whose `pairDigest` already has a
   proposed or held edge is skipped (the cache is the store itself). Output is proposed edges only.
5. Write `reports/sweep-runbook.md` with the exact argv sequence, then `npm run build:skills`.

## Verify

`npm run build:skills` leaves no diff on a second run; `fgos coding test run --base <branch point>` green. Pass: both
skills name the keep and drop argv, and the sweep shows no blocking write without `--proposed`.

## Rollback

Revert the phase commit and rebuild skills.
