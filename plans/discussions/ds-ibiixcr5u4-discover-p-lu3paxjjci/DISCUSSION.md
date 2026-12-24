---
id: ds-ibiixcr5u4
title: "Discovery: Gc of dead runs does not handle the PID-namespace case"
status: open
source:
  - p-lu3paxjjci
created: 2026-12-24
case: wf-run-1798109410932-37db2b2f
---

# Discovery: Gc of dead runs does not handle the PID-namespace case

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's stated source does not support its title. land-and-disk-reliability has criteria 1 to 9 only. The 'PID-namespace gc case (criterion 11)' in the same audit belongs to full-gate-green-under-load, where it is the fgctl upgrade/repair test about a background `git gc` behind the holder-lock gate, which the production quiesce scan refuses inside a non-initial PID namespace. That debt is already written on row p-k4tf5aerpc and the owner ruled out a scan option (q-hpop5mji6y). Separately, the process judge does answer Unknown for a record from another PID namespace unless its anchor is dead, so an anchorless record could stay unresolved, but no observed run cleanup failure of that kind was found.

**Open: the missing point**

> Which work this item is meant to be: (a) a real defect in cleaning up dead runs (name the command or sweep, for example run adopt or unit-run retention, and a case where an anchorless foreign-namespace record is kept forever), or (b) only the fgctl gc test debt from full-gate-green-under-load criterion 11, which the owner already ruled out fixing with a production scan option, so the item would be closed or merged into p-k4tf5aerpc. Under (a), 'never keep a dead one forever' also needs a decision on what evidence may prove death when there is no anchor, since the judge refuses to guess.

**Evidence**

> plans/backlog/p-lu3paxjjci-gc-of-dead-runs-does-not-handle-the-pid-namespace-case.md:16 - the item cites 'land-and-disk-reliability criterion 11'
> plans/reports/plan-audit-261211-0830-group-a.md:92-108 - the audit section for 261209-0854-land-and-disk-reliability lists criteria 1 to 9 only
> plans/reports/plan-audit-261211-0830-group-a.md:12-30 - criterion 11 'PID-namespace gc case impossible by owner answer q-hpop5mji6y' is under 261208-1033-full-gate-green-under-load
> plans/261208-1033-full-gate-green-under-load/plan.md:152-154 - criterion 11 is the fgctl gc case run in a test-owned PID namespace, plus umask runs
> test/rust-host/fgctl-upgrade.test.mjs:721 - the gc case is a git that leaves a background gc while borrowing a lock, across upgrade and repair
> packages/holder-lock/rust/src/route.rs:1121 - the quiesce scan refuses when the observer is not in the initial PID namespace
> plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md:23 - the debt is named; owner answer q-hpop5mji6y rules out a scan option
> plans/reports/plan-audit-261211-0830-group-a.md:53 - the audit says this debt is covered only by the p-k4tf5aerpc row text
> packages/process/rust/src/facts.rs:230-235 - a record from another PID namespace is Unknown unless its anchor is dead
> packages/run-supervisor/rust/src/adopt.rs:233-240 - for a best-effort domain, an agent not provably dead keeps the domain non-empty
> packages/run-supervisor/rust/src/controller/sweep.rs:104-121 - unit-run retention keeps any run with an unclosed attempt

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Gc of dead runs does not handle the PID-namespace case
> 
> 
> # Why
> 
> land-and-disk-reliability criterion 11 named the case where a run's pid belongs to another PID namespace and liveness cannot be judged; it stays unhandled.
> 
> # Done when
> 
> A gc over runs whose pid is in another namespace neither frees a live run nor keeps a dead one forever.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Which work this item is meant to be: (a) a real defect in cleaning up dead runs (name the command or sweep, for example run adopt or unit-run retention, and a case where an anchorless foreign-namespace record is kept forever), or (b) only the fgctl gc test debt from full-gate-green-under-load criterion 11, which the owner already ruled out fixing with a production scan option, so the item would be closed or merged into p-k4tf5aerpc. Under (a), 'never keep a dead one forever' also needs a decision on what evidence may prove death when there is no anchor, since the judge refuses to guess.

Source: p-lu3paxjjci
