# Phase 14: Closed items move to the archive

Parked: branch domain-agnostic-item-component/p14 is reviewed and gate-green in a dry run, but its land is refused git-output-limit at prepare (ticket c-22197-1797179805785); lifts: supervisor

Status: ready. Capability: code:implement. Decision: D32 (only closed items leave `plans/backlog/`, once, batched, links repointed).

## Inputs
- Phase 7's `archive_moves`, phase 9's checkpoint render (which moves future closes).
- Every link to `plans/backlog/<file>` in `plans/` and `docs/` (`rg -n "backlog/p-|backlog/[a-z0-9-]+\.md"`).

## Footprint
- `plans/backlog/**`, `plans/backlog-archive/**`, `plans/**/*.md`, `docs/**`

## Steps
1. Run a link check over `plans/` and `docs/` and save the broken-link baseline in the phase report.
2. Move every item file whose status in the store is `done` or `wontfix` to `plans/backlog-archive/` (about 507 on 2026-12-05).
3. Repoint every path link to a moved file in the same change; regenerate `plans/backlog.md` through the checkpoint render.
4. Check that `fgos backlog show` on a moved item and the land door's item-path check (taught in phase 9) both accept the archive path; this phase lands data and links only.
5. Run the link check again: no new broken link.

## Verify
`ls plans/backlog` holds no closed item; the link check shows no new broken link; `npm test` passes.

## Rollback
`git revert` the move commit (one commit).
