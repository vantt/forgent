---
id: ds-sqt5g5ql4q
title: "Discovery: Small corrections to the supervisor design (supervisor, priority medium; source: `docs/discussions/supervisor-review/DISCUSSION.md` §7 T0)"
status: open
source:
  - p-xdgjxoqluw
created: 2026-12-24
case: wf-run-1798137977980-02228ad7
---

# Discovery: Small corrections to the supervisor design (supervisor, priority medium; source: `docs/discussions/supervisor-review/DISCUSSION.md` §7 T0)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> F3 is already fixed. F2 is fixed except for the old phrase 'drives a plan to done' in the summary line of core/agents/supervisor.yaml. F1's row no longer says rebase, but its required wording (merge the trunk into the branch) is contradicted by later coding doctrine, which prefers rebase. F4 asks to change behaviour that the Event Store spec and its tests require. G7 is still mechanically possible, but what 'enabling must not wake' covers is not stated.

**Open: the missing point**

> (1) F4: the target behaviour is not stated. An end-trigger failure is recorded on a successful verb by design (spec and tests), so decide whether to close F4 as intended behaviour (recommended: the message now carries the failing step and detail), or to change what the record says, naming how. (2) G7: decide what enabling must not do: only the first pulse does not wake, or events that predate enabling never wake the supervisor (the latter could leave an already-ready plan unadmitted). (3) Scope: confirm F1 is closed by the 2026-12-16 doctrine (recommended) rather than rewritten to say merge.

**Evidence**

> domains/coding/skills/fgos-coding-delivering/references/land-refusals.md:8 - the land-conflict-aborted row says bring the branch up to the target as the domain doctrine says; it does not say rebase or merge
> domains/coding/AGENTS.md:30 - coding doctrine says rebase onto the target and prefer rebase over merging it
> docs/platform/supervision/spec.md:386 - 2026-12-16: PS-3 (merge, never rebase) binds the land door, not the agent; for code the coding doctrine prefers rebase
> core/agents/supervisor.yaml:3 - the description already states the project-wide role
> core/agents/supervisor.yaml:12 - the summary line still says 'drives a plan to done'
> docs/platform/supervision/spec.md:8 - spec header says Implementation: Live
> plans/261118-1045-project-supervisor/plan.md:4 - status: done
> plans/261118-1045-project-supervisor/reports/integration.md:91 - F4's origin: the fault was logged even when the verb succeeds and misled the window-1 diagnosis
> apps/fgos/src/invocation_doors.rs:397 - a trigger never fails the invocation and records the error it met
> docs/platform/event-store/spec.md:526 - an end-trigger failure is left in the invocation-fault log as the one trace for a failure with no caller to read it
> apps/fgos/tests/cli_tests.rs:2699 - an owning test expects exit 0 plus an event-store-end-trigger record
> docs/platform/event-store/spec.md:1264 - the fault message now carries the failed step's code and detail
> docs/platform/scheduler/spec.md:93 - the detect and keep jobs run at the detect cadence under the watcher.enabled switch
> packages/distribution/rust/src/timer.rs:354 - the systemd timer has OnBootSec=60 and is enabled with --now at line 692; launchd sets RunAtLoad at line 408
> packages/supervision/rust/src/watcher.rs:702 - a first tick looks back lookback_sec from now, so it can raise earlier events
> packages/supervision/rust/src/keep.rs:403 - the keeper wakes the supervisor for the oldest open event whose action is wake-supervisor; no first-run exemption appears in this block
> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:90 - G7 is recorded as open with no chosen behaviour

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Small corrections to the supervisor design (supervisor, priority medium; source: `docs/discussions/supervisor-review/DISCUSSION.md` §7 T0)
> 
> 
> # Why
> 
> F1: the lead skill row `land-conflict-aborted` says rebase, it must say merge the trunk into the branch. F2: `core/agents/supervisor.yaml` still describes the per-plan role. F3: the spec header and the plan status are stale. F4: an `event-store-end-trigger` fault is logged when the verb succeeds. G7: enabling the watcher must not wake the supervisor. Can go at any time.
> 
> # Done when
> 
> F1-F4 and G7 are fixed; `npm test` passes for the touched skills (render check) plus the owning test for F4 and G7.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) F4: the target behaviour is not stated. An end-trigger failure is recorded on a successful verb by design (spec and tests), so decide whether to close F4 as intended behaviour (recommended: the message now carries the failing step and detail), or to change what the record says, naming how. (2) G7: decide what enabling must not do: only the first pulse does not wake, or events that predate enabling never wake the supervisor (the latter could leave an already-ready plan unadmitted). (3) Scope: confirm F1 is closed by the 2026-12-16 doctrine (recommended) rather than rewritten to say merge.

Source: p-xdgjxoqluw
