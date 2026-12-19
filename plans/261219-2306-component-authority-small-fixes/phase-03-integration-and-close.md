# Phase 3: Integration, architecture-gate evidence and close

Rows p-xpd3c42wr7 (evidence only), p-xtgvunuvxy (phase 4's evidence), p-imqzfvepfo (parent), the split-out
p-bvyl3pda2x, and p-iumxmviudu (owner question q-ah2p6wkbyp). Capability: `code:test`.

## Inputs

- `plans/261219-2306-component-authority-small-fixes/plan.md`: Outcome, criteria 4 to 6.
- `fgos backlog show p-xpd3c42wr7 --json`, `fgos backlog show p-bvyl3pda2x --json`.
- The phase 1, 2 and 4 reports and commits, merged into the plan branch.
- `docs/platform/component-authority/spec.md`: the decisions "Thứ tự `hexagon` đổi ..." (closes p-xpd3c42wr7
  item 1 and records the deletion of item 2's lines) and "Crate root chỉ khai module ..." (why p-bvyl3pda2x is split
  out).

## Files this phase may write

`plans/261219-2306-component-authority-small-fixes/reports/` only.

## Steps

1. On the plan branch with phases 1, 2 and 4 merged, run `fgos coding authority check --all --json` and save the
   output as `reports/authority-check-all.json`. Criterion 4 must hold: 0 violations, 0 problems, 0 unchecked, no
   `changesNothing: true`, no `packages/run-supervisor/` path among the violations.
2. Confirm that `rg -n "decision-question.mjs|work-dispatch.mjs" packages/component-authority/model/` finds nothing.
3. Confirm `fgos backlog show p-bvyl3pda2x --json` carries `depends-on p-y6kt3hpykj`. If it does not, write it with
   `fgos backlog link p-bvyl3pda2x --depends-on p-y6kt3hpykj`.
4. Run the closing gate `fgos release check --worktree <plan worktree>` and keep its `noNewRed` answer.
5. Write the closing report `reports/<lead>-<date>-closing.md` with these sections: per row, the Done when and its
   evidence (commit, test name, report file); p-xpd3c42wr7 closed by evidence (criterion 4 and the spec decision);
   p-bvyl3pda2x split out, with its reason and link; p-zzljnwthbk closed earlier by `261219-1050-fast-p-zzljnwthbk`;
   p-xtgvunuvxy closed by phase 4 (criteria 7 and 8), with the live-fact list of criterion 9 as `## Named debt` and
   a backlog row asked from the secretary when the list is not empty; p-iumxmviudu with the state of q-ah2p6wkbyp,
   left open unless it was widened into this plan.
6. Land the plan branch with `fgos land <plan branch>`.

## Verify

Criterion 4's output saved and matching, the closing gate `noNewRed: true`, and the land accepted.

## Rollback

This phase writes only reports. If the closing gate shows new red, do not land: fix it in the owning phase's
footprint and run this phase again.
