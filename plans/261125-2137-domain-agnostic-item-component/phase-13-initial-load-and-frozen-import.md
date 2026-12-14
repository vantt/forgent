# Phase 13: Initial load and the 298 frozen items

Status: done (load run 2026-12-13; triage question q-mfgdgdechh, answered A by the owner on 2026-12-14: the 44 rows the triage could not judge stay open backlog rows for normal grooming; layer-b `parked` refusal recorded as debt in reports/frozen-work-triage.md). Capability: code:implement (load and import), then the triage as its own step. Decisions: D25, criterion 10 (`debt-ok`), D24; D2 of ds-aj3jnoasai.

## Inputs
- Phase 8's `fgos backlog import` and `add`; phase 9's checkpoint render.
- The frozen Work store (read through `fgos list --json` or the store reader, read only).
- `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md` row 47 (298 open: todo 166, blocked 114, doing 10, awaiting-approval 4, other 4).

## Footprint
- `plans/backlog/**`
- `plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md`

## Steps
1. Initial load: run `fgos backlog import` over every `plans/backlog/*.md`, every `plans/*/plan.md` and every `plans/discussions/*/DISCUSSION.md`; every row's facts and every plan's and discussion's status, claim and phase statuses are now events; report the counts and any refused file with its reason. A `running` plan or a claimed discussion also gets its claim ref through `fgos backlog claim` from its current holder's machine (`host`), or, when that machine is not this one, is listed in the report for that machine to claim; no running lead is stopped.
2. Frozen import: for each open frozen item, `fgos backlog add` with its title and description as prose, layer-b status `parked`, origin `work-store` and its `tsk-` id as facts, and its `deps` as `dependsOn` where both ends were imported.
3. The new files ride the next portfolio land as pending files (no land of their own, D2); the checkpoint render goes with it.
4. Triage: an agent reads each imported item against main and today's backlog; closes the clearly obsolete as `wontfix` with a reason, keeps the clearly live, and lists the uncertain.
5. Write `reports/frozen-work-triage.md` (closed with reasons, kept, uncertain) and ask the owner the uncertain list as one question (host step); record its `q-` id in the report.

## Verify
`fgos backlog query ready` and `fgos backlog show <one imported id>` answer from the view; the import count equals the frozen store's open count; the report and its `q-` id exist. If the triage cannot finish inside the plan, the remainder is named debt in the closing report (criterion 10 is `debt-ok`).

## Rollback
`git revert` the land; compensate the imported items with `wontfix` events, or retire the stream (plan.md "Unattended run").
