# Phase 2: Main-traffic week, programs separated

Row: p-pdh4ucw27i. Size: half an agent session. Wave 1. Starts on or after 2026-12-21 00:00 (Asia/Saigon), never
earlier.

## Inputs

- `plans/261125-2137-domain-agnostic-item-component/plan.md` criterion 17 and
  `reports/lead-261214-0958-closing-report.md` "Named debt" item 2.
- `plans/discussions/ds-aj3jnoasai-merge-slot-hold-time/DISCUSSION.md` §3 row 19 (the path classes and the 2026-12-01
  baseline: 973 commits, 928 plans-only, 2.9% code).
- `reports/planner-261216-2358-leftover-reconciliation.md` § p-pdh4ucw27i (preliminary count and the program split).
- The writes-to-main rule (AGENTS.md, "Writes to Main").

## Files it may write

plans/261216-2346-work-item-leftovers-after-harden/reports/main-traffic-week.md. Scratch scripts go to
`.fgos/runtime/tmp/`, never the repository.

## Steps

1. `git fetch origin`, then list the window:
   `git log origin/main --first-parent --since=2026-12-14T00:00+07:00 --until=2026-12-21T00:00+07:00 --format='@@%h%x09%s' --name-only`.
2. Class each commit by its paths, as row 19: backlog-only (every path under `plans/backlog`), discussion-only (every
   path under `plans/discussions/`), plans-only (every path under `plans/`), docs (only `plans/`, `docs/`,
   `changelog.d/`), code (anything else), empty. "Plans-only share" = backlog-only + discussion-only + plans-only.
3. Attribute each commit to a program: HNR when its subject matches `harden|hnr` (case-insensitive) or a path is under
   `plans/261124-1026-harden-next-round/`; land redesign when its subject matches `land-trunk-transaction-only|ltto`
   or a path is under `plans/261215-1220-land-trunk-transaction-only/`; otherwise other. List the commits whose
   attribution is uncertain (a merge or land subject that names neither) and decide each by its diff.
4. Write `reports/main-traffic-week.md`: the exact commands, a table program × class, the plans-only share over all
   commits and without HNR and land redesign, the 2026-12-01 baseline beside it, and the verdict: pass when the share
   without the two programs is below 10%.
5. If it fails, say what the plans-only commits are (by plan dir and kind: phase report, plan draft, closing report,
   board) so the lead can raise the owner question with the measured cause; the criterion is `[debt-ok]` and does not
   hold the plan.

## Verify

The report exists, its counts re-add to the total of step 1, and re-running its commands on the same `origin/main`
gives the same table.

## Rollback

Delete the report (one file in the plan dir).
