---
phase: 6
title: "Measure topics per retrospective"
status: draft
dependencies: [8, 14]
---

# Phase 6: measure topics per retrospective

Rewritten on 2026-12-27. The old text waited for 5 work items at status `retrospective`, which is no longer a status.
This phase starts its own 5 retrospectives on plans that are already `done`.

## Inputs

- `plan.md`: State on 2026-12-27, acceptance criteria 6 and 10, gaps G1 and G7; backlog `p-ixrbglli5o`, "Done when" item 6.
- `reports/lead-261128-1008-h2-step2-topics-per-retrospective-item.md`: sections 1 (baseline) and 4 (G2) are done;
  sections 2, 3 and 5 wait for this phase.
- `domains/coding/workflows/retro.yaml` (workflow `coding/retro`), `domains/coding/skills/fgos-coding-knowledge/SKILL.md`
  and `core/skills/_shared/doc-writer-door.md`.
- `fgos.doc.locate` records: `fgos metrics query --kind fgos.doc.locate`.
- `docRegistry.enforce` is `true` in this project, so attest refuses a path that is not a registered current path.

## Footprint

`plans/261127-1003-h2-step2-core-write-door/reports/**`; one evidence line in each unit grown under `docs/knowledge/**`,
`docs/how-to/**` or `docs/explanation/**`; dated measurement lines in section 12.1 of
`docs/platform/documentation/subcomponents/document-identity/spec.md`; the step 2 row of section 4 in
`docs/platform/documentation/spec.md`. A composite document that must change (write door step 6) goes through
`fgos supervisor widen`.

## Before starting

Phases 8 and 14 are on main and the activated release carries phase 8: `fgos can-i knowledge attest --doc-path x --capture-id y`, asked from the
lead's session, answers `allow`. Otherwise the lead asks for a release (`plan.md`, Host steps) and waits.

## Steps

1. **Fix the sample first.** Take the 5 plans that became `done` most recently when the phase starts, leaving out
   `lane: fast` plans and this plan. Write their directories into the report before starting any retrospective. Never swap
   one for a plan with more to say.
2. **Run one as a trial, then the other four.** Each has its own worktree `261127-1003-h2-step2-core-write-door-r<n>` and its own
   case, because a lead cannot close a case and an open case holds its worktree. The keeper closes them once this plan is
   `done`. The commands are in `plan.md`, Host steps.
   The request names the done plan's directory; `--plan` is left out, because the door ties a lead's case to its own plan. Use
   the done plan's directory name as the item id (`--capture-id`). The brief gives the worker the slip path
   `plans/261127-1003-h2-step2-core-write-door/reports/records/<done-plan-dir>-<n>/`. The trial shows whether the worker can
   call `fgos doc locate` from its sandbox; if it cannot, the lead stops and raises `coordination-help` instead of falling back
   to `rg`.
3. **Check, land, record.** Follow the lead part of the knowledge skill (phase 8): check each slip, correct it where needed
   and record the lesson. Bring the branch into the plan branch, land the lines with their slips, then run attest or handoff
   with the paths of the landed files. Handoff appends a new event on every call: write the request row's id into `slip.json`
   before calling it, reuse that id on a retry, and look for the event before repeating a call whose answer was lost.
4. **After count (report section 2).** For each plan: claims stated, the decision per claim, units grown, handoffs,
   decisions recorded for a carrier outside the registry, topics or slots opened (expected 0), the locate `partial` flag,
   mentions listed, `missedBySearch` mentions, and whether reading one changed the decision. Confirm the topics with
   `fgos knowledge status` before and after (479 on 2026-12-27). Say beside the numbers that the baseline counts work items
   and this counts plans, and that 0 new topics is true by rule. Lead with the split of claims into grown, handed off and
   already carried, and with the decisions the lead had to change.
5. **Where search lost to the scan (report section 3).** From the `locate-answer.json` files of these 5 runs, with the
   `fgos.doc.locate` count only as a cross-check (its records name no plan, and a failed write is silent): the share of calls with a
   `missedBySearch` mention, the average mentions per call, the terms over the 20-section cap, and each `missedBySearch`
   section the writer then grew or marked `updated`.
   **G1 residue (report section 5).** Count drafts with no backticked name and no `--exact` term whose decision was later
   found wrong. Five plans are too few for a rate, so report the count only.
6. **Collect the lessons.** Read `fgos friction rank` for `knowledge-record-incomplete`. In the report, list per field how many
   slips lacked it, the cause the lead saw, and the practice it proposes. Do not change the skill during the five runs: the
   runs stay comparable, and improving the skill is later work that starts from this list. Then say, from the number of
   slips and corrections, whether recording by the runner (deferred in D11) is worth a backlog row, and open one backlog
   row for the improvements when the list is not empty.
7. **Documents changed together with code.** From the `fgos.doc.write-check` records since the release: judged changes by kind, how many had a ticket, how
   many targets differ from the place meant before the search (`commit` records only), and what `search-again` and `near-copy` would have returned. Read every would-be return by
   hand and mark it right or wrong. Do not wait for two weeks of data: write what there is and its dates. The full reading is criterion 23, the
   secretary's follow-up. If criterion 25 is not met by then, name it as debt in the closing report.
8. **Close.** Add a dated line for G1 to section 12.1 and link the report from the step 2 row of the build order. Land. Then
   set the plan `done` through `fgos backlog set plan:261127-1003-h2-step2-core-write-door --status done`; the row
   `p-ixrbglli5o` closes through this plan.

## Verify

- The report has sections 1 to 5 filled and names the 5 plans fixed in step 1.
- Slips handed in, corrected, sent back and missing are counted, and each one that was not right has its friction record.
- `fgos knowledge status --json`: the topic total is unchanged, or each new topic names the person who asked for it.
- `fgos doc check` passes, and `fgos coding verify --base main --worktree <path>` answers `passed`.

A poor number is a finding, not a failure of this phase.

## Rollback

Revert the commit that carries the evidence lines. Attest and handoff events are additive and stay in the ledger. A bad
result reopens the write-door procedure (phase 4) with the per-plan table as its evidence.
