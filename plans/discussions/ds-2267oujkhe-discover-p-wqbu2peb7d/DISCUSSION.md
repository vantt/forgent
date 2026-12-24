---
id: ds-2267oujkhe
title: "Discovery: Live proof: on the activated release, ready refuses a plan that breaks the plan contract"
status: settled
source:
  - p-wqbu2peb7d
created: 2026-12-24
case: wf-run-1798143000700-a6afc451
---

# Discovery: Live proof: on the activated release, ready refuses a plan that breaks the plan contract

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No product decision is open. The refusal and its code exist in source, the change shipped in a release before the current activation, and the proof is two `backlog set ... --status ready` calls on scratch plans in the main checkout, with the output noted on the row. The live proof has not been run by this discovery.

## 4. Quyết định đã chốt

**D1**

> Run the proof from the main checkout: the check judges <main checkout>/plans/<dir>, so both scratch plans must be there, untracked, and removed afterwards.

**D2**

> Run it as the secretary (the named owner). A planner, a shaper or an unresolved head caller is refused end-state-not-approved before the contract check, which would not prove this criterion.

**D3**

> The broken scratch plan.md must exist and break a named rule: a missing directory also fails as read-failed, so require the refusal to name a contract rule, not only the code.

**D4**

> The valid half needs a scratch plan that passes `fgos coding plan check <dir> --as ready`, including an Unattended run section and an open backlog id under source; run that check first.

**D5**

> The accepted write is a permanent record fact, so set the valid scratch plan to withdrawn right after the evidence is taken, so it is not left ready for admission.

**D6**

> Before the run, confirm the activated release carries the verb; an answer with planCheck "not-shipped" does not count as proof.

## Hand-off

**Outcome (the item as written)**

> Live proof: on the activated release, ready refuses a plan that breaks the plan contract
> 
> 
> # Why
> 
> Plan 261217-2108-plan-contract-one-coding-verb is done on main (28d303d2ed). Its criterion 8 is [core][live-proof: secretary]: the refusal can only be seen on an activated release that carries the plan, so it was recorded as one named follow-up in the closing report (lead-261217-2259-closing-report.md).
> 
> # Done when
> 
> On an activated release carrying 28d303d2ed, `fgos backlog set plan:<scratch dir> --status ready` on a scratch plan that breaks the contract is refused plan-contract-failed naming its errors, and a valid scratch plan goes ready; the evidence is noted on this row.
> 
> # Notes
> 
> Owner of the proof: secretary. It can be done by whoever activates the next rc on this machine.

**Verify command**

> d=plans/scratch-live-proof-broken; test ! -e "$d" || exit 1; mkdir "$d" && printf -- '---\ncontract: plan-v1\ntitle: broken\nstatus: draft\n---\n' > "$d/plan.md"; out=$(fgos backlog set plan:scratch-live-proof-broken --status ready 2>&1); rc=$?; rm "$d/plan.md"; rmdir "$d"; test "$rc" -ne 0 && printf '%s' "$out" | grep -q 'plan-contract-failed' && printf '%s' "$out" | grep -q 'blockedBy'

**Evidence**

> apps/fgos/src/wiring/backlog_host.rs:496-546 - set plan:<dir> --status ready checks owner approval first, then runs the pack's plan check on the main checkout's plan and refuses plan-contract-failed naming up to five errors
> apps/fgos/src/wiring/backlog_host.rs:343-347 - only a planner, a shaper or an unresolved head caller must hold the owner's approval
> apps/fgos/tests/pack_release.rs:269-324 - source proof of the refusal, the accepted write, and planCheck not-shipped on a release without the pack
> domains/coding/rust/src/plan/rules.rs:316-324 - an unreadable plan.md is a read-failed error, so a missing directory also fails
> plans/261217-2108-plan-contract-one-coding-verb/reports/lead-261217-2259-closing-report.md:89-91 - criterion 8 follow-up, owner secretary
> CHANGELOG.md:209 - the ready-asks-the-check change is in the release notes of an earlier rc than the current rc.53
> .fgos/installation/activation.json:8,24 - active release sha256:af1243ee..., activated 2026-12-24 from a local build, after 28d303d2ed (2026-12-17); its contents were not readable to this worker
> .fgos/config.yaml:372-380 - the plan-contract check already calls fgos coding plan check

Source: p-wqbu2peb7d

discussion: settled
