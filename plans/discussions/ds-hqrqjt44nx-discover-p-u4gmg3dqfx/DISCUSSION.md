---
id: ds-hqrqjt44nx
title: "Discovery: Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)"
status: open
source:
  - p-u4gmg3dqfx
created: 2026-12-24
case: wf-run-1798136390104-1db338e0
---

# Discovery: Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The live supervisor list (2026-12-25) has 12 unreadable plans, not 89: 11 carry an old `lane:` value (CFG, IDENT, MAIL, INS, COOK) that the reader refuses, and 1 is the platform program board, which has no phase table with a footprint column. The 11 lane refusals look like a mechanical front matter repair. The program board is not: the item's note keeps it open until the owner decides. The script `plan-contract-check.mjs` named by the item is gone, replaced by `fgos coding plan check`.

**Open: the missing point**

> Owner disposition that defines done for this item. (A) Platform program board 261017-1313 (status running): keep it as a board and add a reader exemption (the 12-09 closing report calls that a plan of its own), give it a plan-v1 phase table, or close it as a plan. (B) Draft 261118-1117-external-ui-integration-multica (P3): withdraw it or finish it. The supervisor reader does not list it as unreadable, so it matters only if done requires `fgos coding plan check --all` to be green; that check was not run (approval required), so whether the draft still fails it is unverified. Done-when in the row is only 'M', so the finish line also needs restating: zero unreadable in `fgos supervisor plans`, or the coding plan check green, or both.

**Evidence**

> fgos supervisor plans --json at 2026-12-24T18:20Z - unreadableCount 12; 10 shown: the program board (phase-table-missing) and 9 refused as `lane "X" is not one of fast`
> apps/fgos/src/wiring/supervision.rs:7977 - the list shows at most 10 unreadable plans while carrying the full count
> rg '^lane: [A-Z]' over plans/*/plan.md - 11 plans carry an old lane value, which with the board accounts for 12; the two not shown are inferred to be 261027-1205-mailbox-v8-cross-machine-delivery and 261030-0323-mailbox-v9-wake-on-mail
> plans/261021-1513-rule-management-group-1a/plan.md:6 - lane: INS on a draft plan; plans/261022-1100-identity-i1-i4-project-machine-session-directory/plan.md:5 - lane: IDENT on a done plan
> plans/261209-0854-heads-records-and-doctor/reports/closing.md:31 - at that time four plans were refused, all phase-table-missing, none for front matter
> plans/261209-0854-heads-records-and-doctor/reports/closing.md:35-42 - owner calls proposed for the drafts and refused plans; the row stays open until they are decided
> plans/backlog/p-u4gmg3dqfx-old-plans-fail-plan-contract-check-all-89-plan.md - note: 'Stays proposed until the owner decides them'; Done when is 'M'
> fgos supervisor plans --json - 261124-1026-harden-next-round, 261020-1757 and 261114-2051 are now done; 261106-1216 is draft; none of these is in the 10 unreadable shown
> plans/261118-1117-external-ui-integration-multica/plan.md:1-10 - contract plan-v1, status draft, no source key
> plans/261217-2109-plan-contract-node-check-retired/plan.md:5 - status done; scripts/plan-contract-check.mjs no longer exists

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Old plans fail `plan-contract-check --all`: 89 plan directories are unreadable to the supervisor (plans, priority medium; source: owner via Miu, 2026-11-21, from the work-data-model lead's criterion 7 question)
> 
> 
> # Why
> 
> `fgos supervisor plans` lists 89 unreadable plans: some lack front matter (260925-documentation-authority-unification), many carry status values the reader rejects (`complete`, `completed`, `pending`). The owner chose to count criterion 7 of work-data-model as met without these. Fix: list the unreadable plans, map each odd status to the plan-v1 value, repair front matter, and rerun `plan-contract-check --all` green; or retire plans nobody needs.
> 
> # Done when
> 
> M
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Update (plan 261209-0854-heads-records-and-doctor, phase 5): the odd statuses were mapped by `186371db02`, and front matter was repaired in `40bb595cca` and `9a507f8470`; `plan-contract-check --all` now fails one plan. What remains is body gaps and owner choices, listed with a proposed disposition each in that plan's `reports/closing.md`: the two drafts `261118-1117-external-ui-integration-multica` and `261124-1026-harden-next-round`, and the platform program board `261017-1313-fgos-platform-program-board`. Stays proposed until the owner decides them.

**Open point**

> Owner disposition that defines done for this item. (A) Platform program board 261017-1313 (status running): keep it as a board and add a reader exemption (the 12-09 closing report calls that a plan of its own), give it a plan-v1 phase table, or close it as a plan. (B) Draft 261118-1117-external-ui-integration-multica (P3): withdraw it or finish it. The supervisor reader does not list it as unreadable, so it matters only if done requires `fgos coding plan check --all` to be green; that check was not run (approval required), so whether the draft still fails it is unverified. Done-when in the row is only 'M', so the finish line also needs restating: zero unreadable in `fgos supervisor plans`, or the coding plan check green, or both.

Source: p-u4gmg3dqfx
