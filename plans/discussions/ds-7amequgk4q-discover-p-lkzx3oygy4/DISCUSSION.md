---
id: ds-7amequgk4q
title: "Discovery: Integration phase and dormant switch in the plan contract (supervisor, priority medium; source: supervisor-review §7 T5, §6 steps 8-10)"
status: settled
source:
  - p-lkzx3oygy4
created: 2026-12-24
case: wf-run-1798127338992-cada7d10
---

# Discovery: Integration phase and dormant switch in the plan contract (supervisor, priority medium; source: supervisor-review §7 T5, §6 steps 8-10)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A plan declares `toggles:` and `retires:`, and its integration phase states what it switches on and removes ("none" allowed). The close check refuses while a declared toggle marker or retired path remains, including for a withdrawn plan that left dormant code. Today the plan contract only says the integration phase re-runs the gate, the check knows neither declaration, and the door's plan check runs for `ready` but not for `done` or `withdrawn`. The exact frontmatter and marker syntax is left to the implementer.

## 4. Quyết định đã chốt

**D1**

> SR-D5: new capability stays off behind a temporary switch (or unwired) until the integration phase, which switches it on and removes the switch and the old path in the same change; a withdrawn or parked plan closes only once its dormant code is finished or removed.

**D2**

> SR-D10: a plan declares `toggles:` and `retires:`, the close check refuses while a declared toggle marker or retired path remains, and the shared plan contract keeps only the integration step and the declarations while toggle mechanics are coding doctrine.

## Hand-off

**Outcome (the item as written)**

> Integration phase and dormant switch in the plan contract (supervisor, priority medium; source: supervisor-review §7 T5, §6 steps 8-10)
> 
> 
> # Why
> 
> `core/skills/_shared/plan-contract.md` requires an integration phase in which a dormant switch is removed, and `plan-contract-check` checks it; the close check in code refuses a plan whose switch is still present or whose dormant code is unfinished. Independent of the others.
> 
> # Done when
> 
> `plan-contract-check` tests plus a close-check test.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-coding --test all plan_check && cargo test -p fgos --test all pack_release

**Evidence**

> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:124 - SR-D5 settles the integration phase, the temporary switch and the close check
> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:130 - SR-D10 settles the `toggles:` and `retires:` declarations and the refusal at close
> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:100 - G8: each toggle carries a marker naming the plan; the integration phase states what it switches on and removes, "none" allowed
> plans/discussions/ds-yb4uz2p6hz-orchestration-skeleton/DISCUSSION.md:633 - the later skeleton discussion hands T5 on to this row
> core/skills/_shared/plan-contract.md:194 - the Integration bullet asks only for a re-run of the closing gate on the combined tree
> domains/coding/rust/src/plan/rules.rs:445 - the done-specific rule there is the keepOpen check, with nothing about switches or retired paths
> domains/coding/rust/src/plan/port.rs:58 - reads outside the plan files go through PlanPort, which has no search for markers or retired paths
> apps/fgos/src/wiring/backlog_host.rs:496 - check_ready asks the pack only for `set plan:<dir> --status ready`
> apps/fgos/src/wiring/backlog_host.rs:324 - needs_approval covers only plan `ready` and discussion `settled`

Source: p-lkzx3oygy4

discussion: settled
