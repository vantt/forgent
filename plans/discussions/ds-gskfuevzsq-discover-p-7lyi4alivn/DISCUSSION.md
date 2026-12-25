---
id: ds-gskfuevzsq
title: "Discovery: A running plan placed on another machine can be left with no owner and no record of the handover"
status: open
source:
  - p-7lyi4alivn
created: 2026-12-24
case: wf-run-1798141049974-96e29c9e
---

# Discovery: A running plan placed on another machine can be left with no owner and no record of the handover

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row dates from 2026-12-16. Plan 261221-1051-host-aware-claims then added claim --release, --handoff and --take-over, a lead start that refuses from the claim ref, and claim-lost fencing on branch land. The guard the row cites moved from land.rs to plan_guard.rs and now runs only in the head land frame. It still refuses any changed host line on a plan running at trunk, without looking at the recorded claim.

**Open: the missing point**

> Which remainder this row still owns. (a) Nothing beyond what p-fexngskgm4 already states: the head paths land accepts a changed host only when it equals the recorded claim host; then p-7lyi4alivn is superseded or merged with that row. (b) Also a change of behaviour after a release: today a released running plan keeps its old host line, a hand-started lead passes, and admission holds it host-unnamed; and a pin cannot be moved while another machine holds the claim (--no-host is allowed, then take-over). No evidence says whether either is a defect the owner wants closed. Recommended: (a), mark this row delivered or merged and keep the guard fix in p-fexngskgm4.

**Evidence**

> docs/platform/work-state/spec.md:66 - claim ref with --handoff, --take-over (unpinned, stale or retired holder), --advance, --release, claim-lost fencing, pin and hint
> apps/fgos/src/wiring/backlog_door.rs:1037-1069 - handoff is by the holder, one epoch higher, refused item-pinned if the pin is not the target
> apps/fgos/src/wiring/backlog_door.rs:1122-1157 - release by the holder deletes the claim ref and records ArtifactClaimReleased with a reason
> apps/fgos/src/wiring/head_session/start.rs:415-443 - lead start refuses held-lead:<role>@<host> or held-other-machine:<host>; with no claim it passes
> apps/fgos/src/wiring/backlog_door.rs:747-758 - set --host is refused only when the plan is running and another machine holds the claim; --no-host is not checked
> packages/work-item/rust/src/render/artifact.rs:197-201 - the rendered host line comes from the claim; render_artifact's doc (lines 219-222) says a fact the view does not hold leaves its line alone
> packages/supervision/rust/src/plan_guard.rs:118-125 - host-change-refused compares trunk and new bytes of a running plan, never the recorded claim
> packages/run-supervisor/rust/src/head_relay.rs:393-397 - the guard runs on a head's paths land before any ticket
> docs/platform/supervision/spec.md:95 - a running plan with no claim host and no live lead is held host-unnamed and raised; a pin change on a running plan is refused
> packages/session-host/contracts/head-permissions.v1.json:45 - 'backlog claim' is allowed for one head persona (line 116 denies it for another)
> plans/261213-0816-fast-lane-and-unblocking/plan.md:4,92 and plans/261213-0816-land-and-run-fail-early-visible/plan.md:4,50 - both plans named by the row are now done with host fg-server2-jdp2bv
> plans/backlog.md:131 - p-fexngskgm4 is still proposed and asks for the guard to accept the claim-recorded host

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A running plan placed on another machine can be left with no owner and no record of the handover
> 
> 
> # Why
> 
> Plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible were running with host fg-server-sqs7es and claim null while the owning machine had stopped working on them. Nothing marked them released or closed, so this machine could start leads on them (the keeper shows them as running elsewhere and does not, but a hand start has no such check once the claim is empty). The first paths land after the move was then refused host-change-refused, because the host the claim carries differs from the host in plan.md, and the spec offers no verb to move the host of a running plan; the fix needed a hand commit pushed from a clean worktree.
> 
> # Done when
> 
> The machine that stops working on a running plan records a release or a handover through one verb, and a lead start or a paths land on another machine either follows that record or refuses naming it; the host of a running plan can be moved through a supported verb, with the land guard left in place for every other change.
> 
> # Notes
> 
> Found 2026-12-16 by the supervisor. Related: the host-change guard in packages/supervision/rust/src/land.rs (require_host_unchanged), the Placement rule in docs/platform/supervision/spec.md, and backlog row p-fexngskgm4 opened by a lead the same day for the refusal itself.

**Open point**

> Which remainder this row still owns. (a) Nothing beyond what p-fexngskgm4 already states: the head paths land accepts a changed host only when it equals the recorded claim host; then p-7lyi4alivn is superseded or merged with that row. (b) Also a change of behaviour after a release: today a released running plan keeps its old host line, a hand-started lead passes, and admission holds it host-unnamed; and a pin cannot be moved while another machine holds the claim (--no-host is allowed, then take-over). No evidence says whether either is a defect the owner wants closed. Recommended: (a), mark this row delivered or merged and keep the guard fix in p-fexngskgm4.

Source: p-7lyi4alivn
