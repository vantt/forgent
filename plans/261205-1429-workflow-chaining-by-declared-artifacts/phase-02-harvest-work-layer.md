# Phase 2: Harvest the deleted Work layer from history

**Done 2026-12-16** (planner, owner chose A in chat): `reports/harvest-work-layer.md` has 51 behaviour rows, each
with one disposition: 29 present, 7 carry, 3 carry + idea, 1 idea, 11 dropped. Its "Carry-as-data rows, by phase"
table is now written into phases 1, 3, 4 and 5. Its 3 ideas for the owner are not built (RUL104).

Honors DB8 (every behaviour of the old Work modules gets a disposition: present, moved or dropped) and row B9's first
pass, read together with D-ADR0093 (`docs/platform/work-state/spec.md`, 2026-12-15: Work is deleted, not ported; the
harvest "can read git history after deletion", HNR inventory `reports/phase-00-inventory-t7-work-state.md` Q2).
Read-only: it writes one report and no code. Owner question 1 (plan.md) decides what "moved" may mean; the default is
"carried as data by one of the six workflow definitions", never new code.

## Inputs
- DISCUSSION.md §3 row B9 (first pass).
- The modules at the parent of their deletion commit (`git show <commit>^:<path>`):
  - `src/runner/loop.mjs`, `bin/fgos-runner.mjs`, `src/runner/fanout-batch.mjs`: `6943966d04` (HNR 5d, land point 1);
  - `src/runner/operation-choice.mjs`, `src/intake/discovery.mjs`, `src/verbs/state/step.mjs`: `471aa547aa` (HNR 5g,
    land point 1);
  - `src/state/retro-pool.mjs`, `src/state/cleanup-pool.mjs`: `0cc9002e66` (HNR 5h, land point 1);
  - `src/state/discover-pool.mjs`, `src/state/plan-pool.mjs`: `0ba83e898c` (sweep after 5g/5h, land point 1);
  - `src/runner/work-dispatch.mjs`, `src/runner/anti-loop.mjs`, `src/state/step-fsm.mjs`: `c59e306753` (HNR 5m, land
    point 2).
  Their tests at the same parents (`test/runner/`, `test/state/*-pool.test.mjs`).
- The Rust case engine `packages/workflow/rust/` and `packages/execution/rust/` (where "present" behaviour lives).

## Footprint
`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md`.

## Steps
1. List every exported function and test title of each module at its deletion parent
   (`git show <c>^:<path> | rg -n "^export"`, `rg -n "^test\("`).
2. Group them into behaviours, one plain line each.
3. Give each behaviour one disposition with evidence:
   - **present**: owning Rust code and its test (file + test name), e.g. per-step `verify`, round cap
     (`maxRounds` in `packages/workflow/rust/src/records.rs`), rigor, CAS ledger writes;
   - **carried**: the short workflow and key that carries it as data (a `must` row naming an existing check, an
     activity, a decision), for phase 3 to write: B9's candidates are the RUL45 worker-discovered report and verdict
     block (`parseDiscoveredBlocks`, `parseVerdictBlock`) for `discover`/`deliver`, the review evidence checks
     (`hasValidReviewEvidenceRefs`, `extractMediumPlusRisks`, `deriveCandidateReviewRefs`) for `deliver`'s review,
     the cleanup TTL gate for `cleanup`, the anti-loop visit counter and miss breaker against the round cap;
   - **dropped**: why (behaviour removed by D-ADR0093, belongs to set C such as pool ordering, `rankImpact`, deps and
     lineage readiness, or needs new code: then it is also listed as an owner idea with problem, evidence and gain).
4. End with two tables: "carried" (behaviour → workflow file and key, for phase 3) and "owner ideas".

## Verify
Every behaviour row has one disposition and an evidence path. The lead reads the "carried" table before phase 3
starts.

## Rollback
Delete the report.
