---
id: ds-v3czqvjstq
title: "Discovery: Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission"
status: open
source:
  - p-6l2wynngvu
created: 2026-12-24
case: wf-run-1798136376527-a768b42c
---

# Discovery: Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Part of the row is already built since it was written: a hard pin (`host`), a soft per-item preference (`preferHost`), a published number of free leads per machine, claim refs on origin and takeover of a stale holder. These act mainly at plan admission and the claim sweep. No decision read says how an item gets its machine across discovery, shaping, planning, execution and close, so a person has to shape it.

**Open: the missing point**

> Four policy choices are open, plus the scope. (1) Preference source: only the hand-set per-item hint, or an automatic rule or per-machine/per-goal setting (today no per-machine config key decides placement, so adding one reverses that). (2) Affinity to earlier phases: none, soft or hard, and whether discovery and shaping count toward it; neither the hint readers nor the discovery start use any such fact. (3) Movement: when an item may move apart from a stale holder, for example a busy or full preferred machine, or a handover of a running plan. (4) Pull order: keep one machine-independent order with machine holds as a filter, or rank differently per machine. Scope: whether the cross-machine claim gaps for discovery (p-cqzv55d2w6) and shaper start (p-pfp2bf5vtp) and the handover defects (p-7lyi4alivn, p-fexngskgm4) belong to this design or stay separate rows.

**Evidence**

> plans/backlog/p-6l2wynngvu-choose-which-machine-takes-an-item-across-all-its-phases-shape-plan-execute-close-not-only-at-plan-admission.md:20 - done means a settled discussion on preference, capacity, affinity, movement and pull order, then a built plan
> plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md:58 - the owner asked for a better automatic process for machine choice across all phases; it was moved to this row for its own discussion
> docs/platform/supervision/spec.md:95 - `host` is a hard pin, `--prefer-host` a soft hint read at admission; no per-machine config key decides placement; the pin of a running plan cannot be changed
> docs/platform/supervision/spec.md:93 - claim refs hold ownership; a live machine takes over an unpinned claim of a stale holder, and a fresh holder keeps its claims
> docs/platform/supervision/spec.md:151 - each machine publishes freeLeads; the only two hint readers are admission's preference and the claim sweep
> packages/supervision/rust/src/portfolio.rs:531 - admission holds a plan `held-other-machine` on a pin and `held-preferred` on a preference for another machine
> packages/supervision/rust/src/portfolio.rs:641 - a plan inherits the pin or preference of the rows it cites under `source`
> apps/fgos/src/wiring/supervision.rs:1033 - a preference holds only while the preferred machine is fresh and would take a lead
> packages/supervision/rust/src/pull_order.rs:124 - the machine enters admission only as a hold filter over plans in input order
> apps/fgos/src/wiring/head_session/start.rs:513 - a planner claims its input at start and a lead checks origin (line 522); a shaper only gets a worktree (line 528)
> plans/backlog/p-cqzv55d2w6-two-machines-discover-the-same-backlog-row-at-the-same-time-because-a-discovery-start-takes-no-claim-on-origin.md:13 - both machines ran discovery for the same rows because a discovery start takes no claim
> plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md:82 - the owner chose the soft preference as non-blocking, with the hard pin unchanged

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission
> 
> 
> # Why
> 
> Owner 2026-12-20 (ds-paus4buons round 15): choosing the next item is tied to which machine does it and which machine is preferred, across every phase from planner to execution and after. Today placement is only the plan-level host field, set first-come at admission (supervision spec, Placement, ds-izibwo45vm); shapers and planners start wherever the start runs, no per-machine key decides placement, and a plan can be stranded on another machine (p-7lyi4alivn, p-fexngskgm4).
> 
> # Done when
> 
> A settled discussion states how an item gets its machine (preference, capacity, affinity to earlier phases), when it may move, and how the pull order uses it, and a plan built from it is done.
> 
> # Notes
> 
> Prior art: ds-izibwo45vm-plan-claim-who-and-where; supervision spec Placement section; owner order 2026-12-07 split plans across the two machines. Related: ds-sknrxghtdg (value order), p-kvqp2ih4mf (capacity gate).
> 
> Seen 2026-12-24: both machines ran discovery for p-5tprbf4be4 at the same time and each landed a settled discussion (ds-ijsog53bhr as 8681d2d1ca, ds-3kdhsjis37 as 5106e4704b). Discovery takes no claim on the item, so one of the two runs was wasted and the row could have got two planners.

**Open point**

> Four policy choices are open, plus the scope. (1) Preference source: only the hand-set per-item hint, or an automatic rule or per-machine/per-goal setting (today no per-machine config key decides placement, so adding one reverses that). (2) Affinity to earlier phases: none, soft or hard, and whether discovery and shaping count toward it; neither the hint readers nor the discovery start use any such fact. (3) Movement: when an item may move apart from a stale holder, for example a busy or full preferred machine, or a handover of a running plan. (4) Pull order: keep one machine-independent order with machine holds as a filter, or rank differently per machine. Scope: whether the cross-machine claim gaps for discovery (p-cqzv55d2w6) and shaper start (p-pfp2bf5vtp) and the handover defects (p-7lyi4alivn, p-fexngskgm4) belong to this design or stay separate rows.

Source: p-6l2wynngvu
