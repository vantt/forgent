---
phase: 6
title: "Measure topics per retrospective"
status: draft
dependencies: [5]
---

# Phase 6: measure topics per retrospective

Rewritten on 2026-12-27. The old text waited for 5 work items at status `retrospective`, which is no longer a status.
This phase starts its own 5 retrospectives on plans that are already `done`.

## Inputs

- `plan.md`: State on 2026-12-27, acceptance criteria 6 and 10, gaps G1 and G7; backlog `p-ixrbglli5o`, "Done when" item 6.
- `reports/lead-261128-1008-h2-step2-topics-per-retrospective-item.md`: sections 1 (baseline) and 4 (G2) are done;
  sections 2, 3 and 5 wait for this phase.
- `domains/coding/workflows/retro.yaml` (workflow `coding/retro`), `domains/coding/skills/fgos-coding-knowledge/SKILL.md`
  and `core/skills/_shared/write-door.md`.
- `fgos.doc.locate` records: `fgos metrics query --kind fgos.doc.locate`.
- `docRegistry.enforce` is `true` in this project, so attest refuses a path that is not a registered current path.

## Footprint

`plans/261127-1003-h2-step2-core-write-door/reports/**`; one evidence line in each unit grown under `docs/knowledge/**`,
`docs/how-to/**` or `docs/explanation/**`; dated measurement lines in section 12.1 of
`docs/platform/documentation/subcomponents/document-identity/spec.md`; the step 2 row of section 4 in
`docs/platform/documentation/spec.md`. A composite document that must change (write door step 6) goes through
`fgos supervisor widen`.

## Before starting

The grant for `fgos knowledge attest` and `fgos knowledge handoff` is decided (`plan.md`, Beyond the rule). Without it the
phase does not start.

## Steps

1. **Fix the sample first.** Take the 5 plans that became `done` most recently when the phase starts, leaving out
   `lane: fast` plans and this plan. Write their directories into the report before starting any retrospective. Never swap
   one for a plan with more to say.
2. **Run one as a trial, then the other four.** Start each with
   `fgos workflow start coding/retro --plan plans/<done-plan-dir>`. Use the plan's directory name as the item id
   (`--capture-id`). The trial shows whether the worker can call `fgos doc locate` from its sandbox; if it cannot, the lead
   stops and raises `coordination-help` instead of falling back to `rg`.
3. **Land, then record.** Land the evidence lines, then run attest or handoff for each claim: attest reads the main
   checkout's HEAD.
4. **After count (report section 2).** For each plan: claims stated, the decision per claim, units grown, handoffs,
   decisions recorded for a carrier outside the registry, topics or slots opened (expected 0), the locate `partial` flag,
   mentions listed, `missedBySearch` mentions, and whether reading one changed the decision. Confirm the topics with
   `fgos knowledge status` before and after (479 on 2026-12-27). Say beside the numbers that the baseline counts work items
   and this counts plans.
5. **Where search lost to the scan (report section 3).** Over the locate calls of these 5 runs: the share of calls with a
   `missedBySearch` mention, the average mentions per call, the terms over the 20-section cap, and each `missedBySearch`
   section the writer then grew or marked `updated`.
6. **G1 residue (report section 5).** Count drafts with no backticked name and no `--exact` term whose decision was later
   found wrong. Five plans are too few for a rate, so report the count only.
7. **Close.** Add a dated line for G1 to section 12.1 and link the report from the step 2 row of the build order. Land. Then
   set the plan `done` through `fgos backlog set plan:261127-1003-h2-step2-core-write-door --status done`; the row
   `p-ixrbglli5o` closes through this plan.

## Verify

- The report has sections 1 to 5 filled and names the 5 plans fixed in step 1.
- `fgos knowledge status --json`: the topic total is unchanged, or each new topic names the person who asked for it.
- `node scripts/doc-health.mjs` passes, and `fgos coding verify --base main --worktree <path>` answers `passed`.

A poor number is a finding, not a failure of this phase.

## Rollback

Revert the commit that carries the evidence lines. Attest and handoff events are additive and stay in the ledger. A bad
result reopens the write-door procedure (phase 4) with the per-plan table as its evidence.
