# Phase 2: Harvest the Work layer

Honors DB8 (cut 2 deletes nothing until every behaviour is marked present, moved or dropped) and row B9's
first pass. Read-only: it writes one report and no code.

## Inputs
- DISCUSSION.md §3 row B9 (first pass) and row B3 (importer scan).
- Modules: `src/runner/loop.mjs`, `bin/fgos-runner.mjs`, `src/runner/operation-choice.mjs`,
  `src/runner/work-dispatch.mjs`, `src/runner/fanout-batch.mjs`, `src/runner/anti-loop.mjs`,
  `src/state/{discover,plan,retro,cleanup}-pool.mjs`, `src/intake/discovery.mjs`, `src/verbs/state/step.mjs`,
  and the `work-driver` row in `packages/component-authority/model/components.yaml`.
- Their tests under `test/runner/` and `test/state/*-pool.test.mjs`.
- The case engine `src/workflow/` (where "already present" behaviour lives).

## Footprint
`plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md`.

## Steps
1. List every exported function and every test title of the modules above (`rg -n "^export"`, `rg -n "^test\("`).
2. Group them into behaviours (one line of plain words each).
3. Give each behaviour exactly one disposition with evidence:
   - **present**: the owning code in `src/workflow/` and its proof test (file + title);
   - **moved**: the target (a short workflow from phase 3, `src/workflow/` module, or the `fgos workflow start
     --units` door for fan-out) and the test that becomes the owning proof;
   - **dropped**: why (behaviour removed, or belongs to set C: pool ordering, `rankImpact`, deps and lineage
     readiness).
   Start from B9's first pass: per-step `verify`, round cap, rigor, CAS writes present; RUL45 worker-discovered
   reports and the verdict block (`parseDiscoveredBlocks`, `parseVerdictBlock`) move to `discover`/`deliver`;
   review evidence checks (`hasValidReviewEvidenceRefs`, `extractMediumPlusRisks`, `deriveCandidateReviewRefs`)
   move to `deliver`'s review step; the cleanup TTL gate moves to `cleanup`; the anti-loop visit counter and miss
   breaker are checked against the round cap.
4. List every non-test importer of each module outside the cut (`rg -l`), including docs, skills
   (`plugins/fgOS/skills/*-next`, `*-loop`), `herdr-dashboard/`, `scripts/`, `package.json` bin. These become
   phase 8's traced footprint; any path not already in phase 8's row goes through `fgos supervisor widen`.
5. End the report with two tables: "moves" (behaviour → target phase) and "importers outside the cut".

## Verify
Every behaviour row has one disposition and an evidence path; `rg -c "^| " reports/harvest-work-layer.md`
counts at least one row per exported function group. The lead reads it before lifting phase 8.

## Rollback
Delete the report.
