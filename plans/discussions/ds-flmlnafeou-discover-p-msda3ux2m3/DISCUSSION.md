---
id: ds-flmlnafeou
title: "Discovery: Prove live that a confined lead opens and gates a workflow case through the head relay on an activated release"
status: settled
source:
  - p-msda3ux2m3
created: 2026-12-24
case: wf-run-1798135155074-a3088f16
---

# Discovery: Prove live that a confined lead opens and gates a workflow case through the head relay on an activated release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> On an activated release carrying phase 14, a confined lead must run propose, start, a writing run inside the case, and gate, and the case must settle integrate with a passing receipt. The main execution risk is child-verified: the relay forwards no --verify, and on this repository lead reports of 2026-12-24 show cargo test --workspace red inside the sandbox, so the gate was not passed.

## 4. Quyết định đã chốt

**D1**

> Evidence is the case ledger read by fgos workflow records --json plus the lead's request result ticket (criterion 6 of plan 261218-2315-lead-case-followups).

**D2**

> A refused gate (entry-milestone-unmet) does not meet Done when: the case has to settle with a receipt.

**D3**

> A lead's run carries no --verify (owner answer A on q-kvrn4kccs2). The proof must use a capability whose declared verify passes where the seat runs it, or wait until it does; it must not reopen that answer.

**D4**

> p-a3pwwllx27, the listed dependency, is done.

## Hand-off

**Outcome (the item as written)**

> Prove live that a confined lead opens and gates a workflow case through the head relay on an activated release
> 
> 
> # Why
> 
> The head relay vectors prove the frames for workflow propose|status|start|gate (plan 261125-1125-orchestration-skeleton-players, phase 14), but no real confined lead has opened and gated a case through the relay on an activated release. The plan carried no live-proof criterion, so this was never tracked; its closing report names it as not proven. Related open row: p-a3pwwllx27 (a lead's workflow propose refusal is cut off).
> 
> # Done when
> 
> On an activated release that carries phase 14, a confined lead session runs workflow propose, start and gate for one case through the relay, and the case settles with its evidence recorded. Owner: run-supervisor.
> 
> # Notes
> 
> Source: closing report plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md, section Live-proof items. Needs a release newer than the one holding the phase 14 commit 2cff766ed6.

**Verify command**

> rg -q '"type":"settle".*"activity":"integrate".*"outcome":"pass"' .fgos/workflow-runs

**Evidence**

> packages/run-supervisor/rust/src/head_relay.rs:781 - only a lead opens or gates a case, in a linked worktree of its own plan
> packages/run-supervisor/rust/src/head_relay.rs:907 - relay gate accepts case, worktree, writes, capability and no activity
> packages/workflow/rust/src/gate.rs:15 - the default gate activity is integrate
> domains/coding/workflows/deliver.yaml:72 - integrate requires child-verified
> plans/261218-2315-lead-case-followups/plan.md:65 - live-proof criterion and its evidence form
> plans/261224-0747-branch-land-retry-already-delivered/reports/lead-261224-0927-branch-land-retry-closing.md:31 - a lead's workflow gate refused entry-milestone-unmet
> plans/261224-0022-fast-p-phiba5v2o4/reports/lead-261224-0225-fast-lane-closing.md:47 - cargo test --workspace in the sandbox is red as on main, so child-verified was never reached
> .fgos/config.yaml:60 - a declared verify is cargo test --workspace
> .fgos/workflow-runs/wf-run-1797997620523-9b48d24d/events.jsonl:25 - a passing child-verified settle exists; the persona that ran it was not checked

Source: p-msda3ux2m3

discussion: settled
