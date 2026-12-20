# Live proof of criterion 7 (row p-blfp65bwfp), 2026-12-20

Release: local rc `e27d4d642cb7` (main `1690aef179`, carries both fast-lane-hardening phases), active on this machine
since 2026-12-20 05:43 UTC.

## Attempts

| Row | Area | Verb call (UTC) | Outcome |
|---|---|---|---|
| p-3y4wu5fmbw (one sentence in `startContext.schema.yaml`) | config | 06:52:40 | The lead withdrew the plan after 2 minutes: the row's only file is a guarded path, so the footprint widen was refused `fast-lane-not-small`. Nothing landed. |
| p-uixkfzbquh | docs | 07:07:27 | `plan-contract-failed`: `docs` is not a row of the authority model (`documentation` is). Plan withdrawn, row closed `wontfix` (a duplicate-text check then blocked reopening it with the right area). |
| p-stne6udwdg (the `fgctl` path in section 5 of `docs/how-to/measure-a-real-case.md`) | documentation | 07:08:50 | Plan admitted with a lead. The lead's `validate-plan` case ran four rounds in 30 minutes and refused `plan-validated` three times (`receipt-evidence-missing`, reality-gate row match) although both seats passed in substance. The lead withdrew and escalated at 14:38:54 (07:38:54 UTC). Nothing landed through the lane. |

## Measure against the four limits (third attempt, the only one that reached a lead on an unguarded file)

- 45 minutes from the verb call to land: **missed**. 30 minutes passed with no land.
- 2 sessions: **missed**. One lead session plus at least four validate-plan unit runs (two seats each).
- 3 commits: not reached. Two commits on main touched the plan (the lane's plan commit, the lead's escalation).
- No supervisor wake attributed to the row: `fgos metrics query --kind fgos.supervisor.wake` over 07:08-07:40 UTC
  returned 0 records, so no wake is attributed.

## What went wrong, and the follow-ups

1. The fast lane's lead runs the full validate-plan case on a one-hunk documentation row, and a receipt refusal that
   is not about the plan (the reviewer's report lacked the six reality-gate scores) loops it. Row opened for the cause.
2. The lane admits a row whose only file is a guarded path (the lead recorded friction `fast-lane-admitted-guarded-row`).
   Row opened for the cause.
3. The lane renders the authority map from the row's `area` label and `fast-lane` is refused only after the plan is
   written when the label is not a model row. Folded into row 2.

The actual documentation fix (`measure-a-real-case.md` section 5) was landed directly, outside the lane.
Criterion 7 stays open on p-blfp65bwfp until a re-measure after the two causes are fixed.
