# Phase 14: The land door runs the citation-drift check on backlog and docs paths

Parked: branch tiers-0-8-late-rows/p14 (tip 3aa0be699f) holds the one approved gate entry, but the land door refuses .fgos/ paths as outside the footprint (row p-v5ee3ud76g), so the owner lands it; lifts: q-kvn3wc5dbv

Capability: `code:implement`. Wave 1. Row: `p-gfdhojihyf` (P1). Owner decision 2026-12-04 12:2x, confirmed in the
supervisor's chat and answered in the question store as `q-bazhsottln`, option A ("Add exactly this one gate
entry"): exactly one `land.gates` entry, this one only.

## Inputs

- `plan.md` Outcome 13, criterion 14; the row's Why (three incidents: 2026-11-19, 11-26, 12-01).
- `.fgos/config.yaml` `land.gates` (near 323-351): each entry is `run` plus optional `when` globs, with `@fgos:doc` and
  `@fgos:why` annotations; `land.gates` is a `protectedConfigPaths` key.
- `scripts/check-decision-citation-drift.mjs` (its CLI; read only: tier-9 phase 9 moves its helpers, not its CLI);
  `test/scripts/check-decision-citation-drift.test.mjs` (read only).
- Both doors already run the `land.gates` entries whose `when` matches a landed path: `fgos land --paths` and `session
  write` (`apps/fgos/src/wiring/session_write_publish.rs`, module comment).

## Files it may write

`.fgos/config.yaml` (this one entry and its annotations only), its report.

## Steps

1. Add one entry after the plan contract check: `run: node scripts/check-decision-citation-drift.mjs`, `when:
   [plans/backlog/**, docs/**]`, with an `@fgos:why` naming the row and the owner decision. Use the config write door if
   one covers `land.gates`; otherwise edit the file and keep every other byte.
2. Measure once: run the command five times on the phase worktree, record the median and the slowest in the report.
3. Show it refuses: on a scratch copy (never main), a backlog row citing a discussion-local id with no gloss makes the
   command exit non-zero naming the finding; the unchanged tree exits 0.

## Verify

`node scripts/check-decision-citation-drift.mjs` exits 0 on the phase tree; the config still loads (`fgos doctor` row for
config, or `npm run fgos:dev -- config show land`); step 3's refusal recorded. Pass condition: criterion 14.

## Rollback

Revert the phase's merge commit; the gate list returns to the four entries it had.

## Note

The main checkout's tracked `.fgos/config.yaml` has carried an uncommitted change (seen 2026-12-04). A dirty tracked file
in main refuses every land that writes the same path (`writes-to-main`), so the lead asks the supervisor to land or
restore it before this phase lands.
