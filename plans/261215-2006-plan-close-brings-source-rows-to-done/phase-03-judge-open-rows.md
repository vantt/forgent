# Phase 3: judge the 20 rows left open under done plans

No code. It can run beside phase 1.

## Inputs

- The table "Rows still open under a done plan" in
  `plans/261215-1953-fast-p-5lz7q2w5ub/reports/lead-261215-1959-fast-lane-escalated.md`: 22 plan-row pairs, 20 rows.
- For each pair: the row file, and the plan's acceptance criteria and closing report (above all `## Named debt`).

## Files it may write

The footprint of phase 3 in `plan.md`. In another plan's `plan.md`, only the `keepOpen` list.

## Steps

1. Scan again: every plan with `status: done` and every `source` id that is neither `done` nor `wontfix` in
   `fgos backlog show <id>` nor under `keepOpen`. Add what is new since 2026-12-15, say what is gone. If a new pair names a
   plan outside the footprint, widen for it.
2. For each row compare its `Done when` with what is on main. Verdict `finished` only when every bullet has evidence (a commit,
   a test, a report line). Otherwise the verdict is `open on purpose`, with what is missing. In doubt it stays open, because a
   closed row cannot be reopened.
3. Write `reports/rows-under-done-plans.md`: row, plan or plans, verdict, evidence or what is missing. Put p-35tyozig4z,
   p-ul4fzg7m7f and p-5lz7q2w5ub under "close after activation" with the other finished rows, each with its exact
   `fgos backlog set <id> --status done`. Mark p-5lz7q2w5ub as waiting for this plan's own close.
4. Put each row judged open under `keepOpen` in every `done` plan that cites it. One plan without it is enough evidence to
   close the row (p-lkankv25yz and p-gjurdvd6a7 are cited by two).
5. Do not change a row's status here: the active release cannot.

## Verify

```bash
node scripts/plan-contract-check.mjs --all
```

Pass: no error this phase added; every pair of step 1 is in the report; every `open on purpose` row is under `keepOpen` in each
`done` plan that cites it.

## Rollback

Revert the phase's commit. No store fact was written.
