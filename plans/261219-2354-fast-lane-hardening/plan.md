---
contract: plan-v1
title: "Fast-lane hardening: one lock from check to lead start, the plan lands ready and is claimed only once origin holds it, and the lead and planner caps honour the fast-lane reserve"
status: draft
priority: P1
blockedBy: []
created: 2026-12-19
source:
  - p-4wrkklzve5
  - p-cogpl73u3o
  - p-g7ncliattc
  - p-blfp65bwfp
keepOpen:
  - p-blfp65bwfp
footprint:
  - plans/261219-2354-fast-lane-hardening/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/src/standing_order_source.rs
  - packages/supervision/rust/tests/fast_lane.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/tests/standing_order_source.rs
  - test/scripts/fixtures/fast-lane-plan/plan.md
  - domains/coding/rust/tests/plan_check.rs
  - docs/platform/supervision/spec.md
  - changelog.d/261219-2354-fast-lane-door-hardening.md
---

# Fast-lane hardening

Mode: standard (two serial code phases in one crate pair, one live-proof follow-up).

Bound row `p-4wrkklzve5` (owner order of 2026-12-19: group the three fast-lane rows into one plan, live proof last).
Children and their Done when: `p-cogpl73u3o` (lock between check and land; failure after the land is recoverable; lead
cap honours the reserve), `p-g7ncliattc` (claim and lead start only once origin holds the plan commit; a busy claim is
waited out or named, with `plan.md` and the store agreeing), `p-blfp65bwfp` (live measure of one real row against four
limits).

## Outcome

`fgos supervisor fast-lane <row>` is safe to call twice, safe to fail half-way, and never leaves the plan file and the
work-item record telling two stories. Two calls for one row leave one plan. The plan always lands `ready`; the claim,
`running` and the lead start happen after the land, through the work-item door, and only once origin holds the plan
commit. Any failure after the land leaves a `ready` plan that the next call for the same row, or the supervisor's own
wake admission, picks up. The keeper and the standing-order planner cap count leads the way admission does: running
fast plans inside `supervisor.fastLaneLeads` do not take a `maxLeads` slot.

## Current state (read 2026-12-19 at `8a38694b1e`)

- `run_fast_lane` (`apps/fgos/src/wiring/supervision.rs` about 5248-5390) catches up, runs `fast_lane::check`,
  decides admission, renders and lands, sets `ready`, catches up again, claims through `wake::Admission::admit`, and
  starts the lead. No lock spans check to land (fault 1 of `p-cogpl73u3o`, unchanged).
- When admissible, the renderer writes `status: running` and `lead:` into the landed `plan.md`
  (`packages/supervision/rust/src/fast_lane.rs` `render`, `Facts.lead`), before the record is even `ready`. That is the
  split story in `p-g7ncliattc` and fault 2 of `p-cogpl73u3o`, and it breaks the plan contract §5 rule that `running`
  and `lead` come from the claim, never from a hand land.
- The second catch-up before the claim came in `253a560466` (2026-12-15, "fast lane catches up before its lead"). It
  pulls origin into the local trunk; it does not prove origin holds the landed commit, which is what the start
  checks. The 2026-12-16 failure may predate the activated release carrying it; the plan does not rely on that and
  makes the order explicit.
- Keeper: since `429fc50de2` (2026-12-17) the lead of a `running` plan fills its admission slot and is not judged
  against the cap, so the literal case of fault 3 (restart of a dead lead of a running normal plan) may already pass.
  Two paths still compare the raw `lead_load`, fast plans included, with `maxLeads`: the keeper's lead slot for a lead
  whose plan is not `running` and its planner slot (`start_hold`, about 3860-3876), and the standing-order planner cap
  (`standing_order_source.rs` about 251-253). Admission alone uses `lead_slot_free` (`supervisor.rs` about 103-115).

Prior art reused: the holder-lock port as the watcher tick uses it (`Resource::new("watcher", ...)`), the wake door's
`admit_on_record` claim path (already tolerant of a claim the same role holds), `lead_slot_free`'s reserve
arithmetic, `run_catch_up`, the golden fixture `test/scripts/fixtures/fast-lane-plan/`.

## Acceptance criteria

1. [core] Two concurrent `fgos supervisor fast-lane <row>` calls for one row leave exactly one plan citing the row;
   the second answers `row-already-planned` (or the resumed answer of criterion 3). Proof: a new case in
   `apps/fgos/tests/supervision_verbs.rs` that runs two calls at once against one scene.
2. [core] The landed `plan.md` of a fast-lane plan always says `status: ready` and carries no `lead:`; `running`,
   `lead` and `base` come only from the claim. Proof: `packages/supervision/rust/tests/fast_lane.rs` against the
   updated golden fixture; `Facts.lead` and the `running` branch of `render` are deleted.
3. [core] A failure after the land (record `ready` refused, origin not yet holding the commit, claim refused or busy,
   lead start refused) leaves the plan `ready` in file and store with no claim, the answer names the hold or the
   refusal code, and a retry of the same call for the same row resumes that plan instead of refusing
   `row-already-planned`; the wake's ordinary admission can also admit it. Proof: cases in
   `packages/supervision/rust/tests/fast_lane.rs` over the post-land sequence with fake ports.
4. [core] The claim and the lead start run only after origin holds the landed commit; a push that is seen late is
   waited for within a bound, then answered as a named hold, never claimed early. A busy record lock at the claim is
   waited out up to the holder-lock busy ceiling, then answered as a named hold. Proof: the late-push and busy-claim
   cases in `packages/supervision/rust/tests/fast_lane.rs`.
5. [core] A running `lane: fast` plan inside `supervisor.fastLaneLeads` does not count against `maxLeads` in the
   keeper's lead slot, the keeper's planner slot or the standing-order planner cap; one function computes that load
   and admission's `lead_slot_free` uses the same one. Proof: `packages/supervision/rust/tests/wake.rs` (the shared
   function) and `packages/supervision/rust/tests/standing_order_source.rs` (the planner cap); the keeper unit tests
   beside `claim_lead_slot` in `apps/fgos/src/wiring/supervision.rs`.
6. [core] `docs/platform/supervision/spec.md` section Fast lane states the new order (lock, land `ready`, origin
   check, claim, start, resume on retry) and the reserve rule for keeper and planner caps; one `changelog.d/` fragment.
7. [core][live-proof: supervisor] One real one-hunk row is sent through `fgos supervisor fast-lane` on the activated
   release carrying this plan and measured from the verb call to its land against the four limits of `p-blfp65bwfp`
   (45 minutes, 2 sessions, 3 commits, no supervisor wake attributed to the row), measured with `git log` and
   `fgos metrics query --kind fgos.supervisor.wake`; the numbers go in `p-blfp65bwfp`, and a missed limit gets its own
   row. Kept open through `keepOpen`; it is the named follow-up at close, owned by the supervisor.

## Non-goals

- Cross-machine mutual exclusion of the fast-lane door. The lock is machine-local, like the watcher tick lock; a fast
  plan carries `host` of the machine that rendered it, and the remaining cross-machine window (two machines' doors on
  one row inside one catch-up) is left as is. If the live proof or a later incident shows it, it becomes its own row.
- Moving the fast-lane door's own lead start onto the keeper (the 2026-12-17 cut-1 non-goal stands).
- Changing `supervisor.fastLaneLeads`, `maxLeads` or `PLAN_CAP` values, or the fast-lane smallness rules.
- Tracing the source of the 2026-12-16 `lock-busy` beyond the claim's own wait (named in `p-g7ncliattc` Notes as not
  traced); the claim waits out or names it either way.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The post-land sequence of the fast-lane door (origin check, claim, start, named hold) as a port-driven function beside `render` | supervision | at: packages/supervision/rust/src/fast_lane.rs; moved out of `run_fast_lane`, which keeps only the wiring |
| The fast-lane door's machine-local lock from catch-up to lead start | holder-lock | reuses `fgos_holder_lock::acquire` with a `Resource` as the watcher tick does; no new lock mechanism |
| The lead load less the fast plans the reserve holds, shared by admission, keeper and planner cap | supervision | at: packages/supervision/rust/src/supervisor.rs; survivor: supervisor::lead_slot_free; retired: the raw `lead_load` vs `maxLeads` comparisons in apps/fgos/src/wiring/supervision.rs start_hold and packages/supervision/rust/src/standing_order_source.rs verdict |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Fast-lane door: lock, land ready, claim after origin](phase-01-fast-lane-door.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/tests/fast_lane.rs, test/scripts/fixtures/fast-lane-plan/plan.md, domains/coding/rust/tests/plan_check.rs | 1 | draft |
| 2 | [Lead and planner caps honour the fast-lane reserve; spec and changelog](phase-02-caps-honour-reserve.md) | 1 | apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/src/standing_order_source.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/standing_order_source.rs, docs/platform/supervision/spec.md, changelog.d/261219-2354-fast-lane-door-hardening.md | 2 | draft |

Both phases write `apps/fgos/src/wiring/supervision.rs`, so they run in order on one plan branch; criterion 7 has no
phase: it runs after release.

Capability of each phase: `code:implement`. Verify for each phase: its own named tests, then
`fgos coding test run --base <branch point>`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land <plan branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two serial phases on one branch, split by fault family (door sequence, then cap arithmetic) because both touch
`supervision.rs` and the second is small; the live proof waits for a release and is a follow-up, not a phase.

## Owner questions

None. The owner's order on the bound row settles grouping and order; every design choice above follows from the child
rows' Done when and the plan contract.

## Outstanding questions

None.

## Risks and rollback

- Medium: the lock held across a land can stall a second caller up to the busy ceiling; acceptable since the second
  call's answer is `row-already-planned` anyway. Proof point for validating: the concurrency case's wall time.
- Medium: changing the golden fixture to `ready` also moves `domains/coding/rust/tests/plan_check.rs`, which reads it;
  the phase updates that test's expectation, not its rule.
- Low: the planner cap now admits one more planner while a fast plan runs inside its reserve; that is the reserve's
  stated meaning.
- Rollback: revert the plan's merge commit on main; no event-store, config or activation state is written by the change
  itself.
