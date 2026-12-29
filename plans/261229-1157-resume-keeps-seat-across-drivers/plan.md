---
contract: plan-v1
title: "A resumed unit run keeps its seats when the resume runs in another kind of terminal"
status: draft
blockedBy: []
footprint:
  - plans/261229-1157-resume-keeps-seat-across-drivers/**
  - packages/seat-binding/rust/src/rank.rs
  - packages/seat-binding/rust/src/model.rs
  - packages/seat-binding/contracts/seat-binding.golden.v1.json
  - packages/seat-binding/rust/tests/golden.rs
  - packages/execution/contracts/bind.v1.json
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - docs/platform/seat-binding/spec.md
  - changelog.d/261229-1157-resume-keeps-seat-across-drivers.md
source:
  - p-ucomzh3ugx
created: 2026-12-29
base: ebd715313654f8185d1e8d16f282cd59156134d6
---

# A resumed unit run keeps its seats across drivers

Mode: standard. Flags: existing covered behavior (the continuity rule and its golden cases), a run dying halfway (what a refused
resume leaves behind). `small` is not honest because the change crosses two components and a contract file.
`impact-analysis: full` by the gate, not used: the callers were found with grep and are listed below.

## Outcome

A blocked unit run can be resumed from any terminal, inside herdr or not, and goes on with the same executor, model and
effort. When a kept seat really cannot go on, the refusal says what is missing, and an answer given with that resume is not
used up if the seat that must run next is the one refused.

## Cause, measured

Read from `unit.json` of the two runs on fg-server2 (`.fgos/assignments/`):

| | `unit-run-1798502095004-aa251948` | `unit-run-1798506115836-add5ed01` |
|---|---|---|
| first driver | every binding `transport: cli`, source `default-cli`: no herdr | the same |
| refused seat, kept invocation | `red-team` round 2, `pi-cli-bwrap` | `producer` round 2, `claude-cli-bwrap` |
| resume | a new controller process, about 08:44 | a new controller process, about 08:58 |
| seen in the resume | refused before any launch | `red-team/1-fb1` bound `pi-herdr-bwrap`, source `herdr-invocation-present` |

- The config did not change: both records carry the snapshot hash `fe1a699b…`.
- An unpinned seat takes the invocation of the driver's surroundings: the herdr one inside herdr, else the cli one
  (`chosen_invocation`, `packages/execution/rust/src/executor_model.rs`).
- A seat with an earlier round must also match the earlier *invocation* (`packages/seat-binding/rust/src/rank.rs`, the
  `walk.continuity` filter). Resumed inside herdr, the candidate says `*-herdr-bwrap`, the kept one `*-cli-bwrap`, nothing is
  left, and the seat is refused.
- It was not quota. The refusal text is that of the identity filter, which runs before any account is looked at. An account
  shortage gives the other text ("has no usable account left").
- For the first run the herdr surroundings of the resume are inferred: nothing was launched, so nothing recorded them. Same cause,
  same config, same text and the same way of running it. The first step of the phase reproduces it.
- The rule in `docs/platform/seat-binding/spec.md` 5.4 point 6 keeps executor, model and effort. It never named the invocation.
  The filter has compared it since the crate was written (`dc65c10495`), so this is a defect against the spec, not a changed decision.

## Approach

**Chosen.**

1. In the continuity filter, compare the invocation only for a candidate whose invocation is pinned (`prefer` entry or
   override). An unpinned one takes the invocation the current surroundings give, as every first round does. Executor, model, pool
   and effort are still compared. The new binding records its invocation, its transport and why, as today.
2. When the filter leaves nothing, the refusal names the first thing that differs (executor no longer a candidate, model, pool,
   effort, pinned invocation, or already failed), the kept value and what is offered now, with the config line where there is one.
3. A resume that brings an answer to a wrong brief first binds the seats it is certain to run (the ones it binds again). If one is
   refused, the resume stops with that reason and the command to repeat; the answer is not recorded and the unit is not settled.

**Rejected.**

- *Pin the kept invocation.* A run started inside herdr and resumed outside it would then need a pane that is not there.
- *Record the first driver's surroundings and reuse them.* Same fault, plus a new stored field.
- *Move the seat to another model when the kept one is gone.* The row allows it, but the spec refuses on purpose: a multi-round
  seat that changes model is a different judge. Clear refusal instead (the row's third point).

**Limit.** A seat that is needed only after another has run (the producer of the second incident) cannot be judged before the
answer is used. Its refusal comes later and settles the unit. The answer stays in the record, and the same
`fgos run --resume` can be given again.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A kept seat drifts to another model or account pool | medium | golden cases: other model, pool or effort still refused |
| A pinned invocation is swapped | medium | golden case: a pinned invocation that differs is refused |
| The early check settles the unit or releases its reservation | medium | engine test: after the refused resume the record is unchanged and the port saw no new settle |
| The early check leases an account | low | `bind_with` reads account state only; the reviewer confirms no lease receipt is written |

## Acceptance criteria

1. [core] The cause of both refusals is measured from the two records. This file, "Cause, measured".
2. [core] A kept seat bound without herdr binds again inside herdr with the same executor, model, pool and effort, and the reverse. `cargo test -p fgos-seat-binding`.
3. [core] A unit blocked by a wrong brief, first driven without herdr and resumed with herdr present and an answer, goes on through a seat that has an earlier round. `cargo test -p fgos-execution-engine unit_run`.
4. [core] A different model, pool, effort or pinned invocation is still refused `seat-continuity-unavailable`, and the detail names what differs, the kept value and what is offered. `cargo test -p fgos-seat-binding` and `cargo test -p fgos-execution golden_bind`.
5. [core] A resume with an answer whose next seat is refused records no answer, settles nothing, and prints the reason and the resume command. `cargo test -p fgos-execution-engine unit_run`.
6. [core] `docs/platform/seat-binding/spec.md` 5.4 point 6 says that the invocation follows the surroundings unless pinned.

## Non-goals

- Letting a head send `fgos run --resume` through its request socket (`p-uakc3mczcz`), and telling a head that a command it waited
  for has run (`p-izxxegvpuq`). Another agent's mail said the owner wants the three rows in one plan. That was not confirmed here, so
  the approval question offers it as an option. They touch other components (session host, supervision) and may widen a permission.
- Continuing the two incident units; their plan has moved on.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Compare a kept seat's invocation only when pinned; name what differs | seat-binding | the existing rule in `rank.rs`, no new module |
| Bind the seats an answered resume must run before recording the answer | execution-core | uses the existing `bind_with` of the unit run |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Keep the seat, name the reason, keep the answer](phase-01-keep-seat-across-drivers.md) | - | `packages/seat-binding/rust/src/rank.rs`, `packages/seat-binding/rust/src/model.rs`, `packages/seat-binding/contracts/seat-binding.golden.v1.json`, `packages/seat-binding/rust/tests/golden.rs`, `packages/execution/contracts/bind.v1.json`, `packages/execution/engine/src/unit_run/run.rs`, `packages/execution/engine/tests/unit_run.rs`, `docs/platform/seat-binding/spec.md`, `changelog.d/261229-1157-resume-keeps-seat-across-drivers.md` | 1 | draft |

Estimate: about 70 lines of source, 180 of tests and contract cases, under one day.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase in one step: the parts share one rule and one test fixture, and nothing outside the worktree changes before the land.

## Owner questions

The approval question; its id is added when it is asked.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

No stored format changes; older records are read as before. Revert the plan's merge commit to undo it.
