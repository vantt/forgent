---
contract: plan-v1
title: "Supervisor and lead self-driving: wakes that admit nothing, duplicate or wrongly restarted leads, idle heads that cannot be woken, stale tickets"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261220-0028-supervisor-and-lead-self-driving/**
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/src/standing_order_source.rs
  - packages/supervision/rust/tests/sources.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/tests/standing_order_source.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/run-supervisor/rust/src/head_ticket.rs
  - packages/run-supervisor/rust/tests/head_relay.rs
  - packages/agent-protocol/rust/src/terminal/claude.rs
  - packages/agent-protocol/contracts/fixtures/terminal/claude/**
  - packages/session-host/rust/tests/typed_wake.rs
  - packages/mailbox/contracts/adapters.v1.json
  - packages/mailbox/rust/store/src/adapters/mod.rs
  - packages/mailbox/rust/store/tests/nudge_typed.rs
  - scripts/lib/instruction-projections.mjs
  - test/setup/instruction-projections.test.mjs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/session-host/rust/tests/forwarder.rs
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - docs/platform/supervision/spec.md
  - changelog.d/**
source:
  - p-fs3fn3enlo
  - p-bzx55qofsm
  - p-f7i2dktbjg
  - p-ab53wmeaho
  - p-rw2ehwhro4
  - p-7r4yxkqx3e
  - p-qwkcyaplwe
  - p-xj5x3zyncm
  - p-7b6bx27ggp
  - p-56oslt7ejt
  - p-z6j6jvmlk5
created: 2026-12-20
---

# Supervisor and lead self-driving

Bound row: `p-fs3fn3enlo` (owner, 2026-12-19): group ten open rows about the supervisor, the keeper and the lead
acting without a person into one plan. The row says to keep the plan `draft`; the planner does not set it `ready`
(the fg-server supervisor would admit it). Rows the parent left out (p-lfvyehvvx7, p-sdwybf7yre, p-r3qqgwtcai) stay
out.

Facts checked on main at `3522026328` before writing (each phase file repeats the ones it needs):

- **p-bzx55qofsm.** The watcher tick (`packages/supervision/rust/src/watcher.rs`, wake choice) calls the wake with no
  look at lead slots. `wake()` (`packages/supervision/rust/src/wake.rs`) always runs `close_finished`, `admit_ready`
  and the keeper; `decide()` already treats capacity-only events (`CAPACITY_KINDS`: `lane-freed`,
  `plan-priority-changed`, plus `plan-became-ready`, `pull-jump`) as handled by the watcher, so that path starts no
  supervisor head. But `admit_ready` writes one `fgos.supervisor.wake` span with outcome `nothing-admissible`
  (error `held-max-leads`) for every held ready plan, under the same span name as the wake itself. The review's 75%
  therefore counts per-plan holds as wakes. `lane-freed` fires on any ended worker attempt, not on a freed lead slot.
- **p-f7i2dktbjg.** The parked-plan gate exists (`sources.rs` gives no lead need when `portfolio::all_parked`; test
  `a_running_plan_whose_remaining_phases_are_all_parked_yields_no_lead_need`). The keeper reads plans from the trunk
  tip (`HostPortfolio` in `apps/fgos/src/wiring/supervision.rs`) and `portfolio::plan_on_record` overlays only the
  plan's status, lead and host from the work-item record, never the phase statuses. A park written through
  `fgos backlog set plan:<dir>#phase-<id> --status parked` is invisible to the keeper until a checkpoint renders it
  to trunk: on 2026-12-18 plan 261217-2009's park reached trunk at 05:12Z, after the 04:25Z restarts.
- **p-ab53wmeaho.** `headName` in `fgos supervisor plans` is `head_name(project_handle, dir)`
  (`packages/supervision/rust/src/supervisor.rs`), never the recorded `lead`; the keeper itself starts by `p.lead`.
- **p-rw2ehwhro4.** No code moves a `running` head ticket (`packages/run-supervisor/rust/src/head_ticket.rs`) whose
  runner died. `tickets_activity` in `supervision.rs` counts any running ticket as Busy, so a dead ticket also keeps
  its head from ever looking idle. `git_incidents.rs` `live_processes` already judges a ticket runner with
  `fgos_process::facts::judge_here` (alive, dead, unrecorded, unjudged).
- **p-7r4yxkqx3e.** Two exact-match tested-version lists exist and have drifted: `session type` uses
  `packages/agent-protocol/rust/src/terminal/claude.rs` (2.1.339, 2.1.337, 2.1.334, 2.1.332); `mailbox --wake` uses
  `packages/mailbox/contracts/adapters.v1.json` `typedNudges.claude.versions` (2.1.332, 2.1.334), whose own `source`
  field names the agent-protocol fixtures. The installed CLI is 2.1.353, in neither list.
- **p-qwkcyaplwe.** `raise_tending_failure` builds an event whose subject is `<item>:<step>`
  (`packages/supervision/rust/src/wake.rs`, `impl Raise for Queue`), so an idle nudge for `head:secretary-miu` has
  subject `head:secretary-miu:idle-nudge`. `names_session` (`supervision.rs`) compares the whole subject with the
  session's role, id, handle and key, so it never matches; this hits every tending event whose item is a role.
- **p-xj5x3zyncm.** The supervisor row is `worktree remove --delivered-to` with `args: {"--delivered-to": ["main"]}`.
  The verb already proves delivery to any branch (`packages/git/rust/src/worktree.rs`, ancestry or tree content, and
  reachable from a non-`refs/fgos/` ref). The row's value matcher (`forwarder.rs` `value_allowed`) knows exact values
  and trailing-`*` prefixes only; plan `261220-0011-head-grants-and-confinement-gaps` phase 07 needs a suffix match
  for the lead and is parked on q-u4vrdmzgfv.
- **p-7b6bx27ggp.** Fix `c4d83fe3ee` is in the activated release `v0.2.0-rc.45`; only the live observation is owed.
  The keeper's `Standing::Idle(_)` turns into no record at all (`standing_order_source.rs`), and `Idle::reason()`
  (`at-cap`, `no-order`, ...) is read nowhere.
- **p-56oslt7ejt.** `core/skills/fgos-lead/SKILL.md` prints `fgos run ... [--provider <id>] [--capability <purpose>]`
  after `decide`, but never tells the lead to take the capability from the phase file's `Capability:` line, and has
  no explicit "never implement a phase yourself" line. Capability routing rules forbid the lead choosing a provider:
  the rule to write is "capability from the phase, executor only from `decide`".
- **p-z6j6jvmlk5.** A head start reads `.fgos/instructions/effective/rules.json` with `EffectiveSet::read`
  (`deny_unknown_fields`); a set compiled by a newer host (field `origin`, commit `279f485fcc`) is refused by an older
  activated host as `start-rule-set-invalid`. The file is compiled by `compileRuleSet` in
  `scripts/lib/instruction-projections.mjs` (run by `npm run build:skills`, part of `verify.regenerate.run`) with
  `FGOS_HOST_BIN` or the activated release. Nothing reads the result back with the host a head will start on. The
  land door runs no verification by design (its `--test` is retired), and adding a `verify.checks` entry touches the
  protected config key `verify`, so the check goes where the file is written.

## Outcome

The supervisor, the keeper and the lead act on the facts of the record without a person stepping in: a wake while
every lead slot is full records one hold, not one per plan; the keeper sees a park the moment it is recorded and
never restarts a parked plan's lead; the supervisor stops and starts a lead under the name the plan records; a
ticket whose runner is gone closes failed; an idle head can be typed into and woken on the installed Claude CLI and
through the event that names it; a rules file the activated host cannot read never reaches main; the supervisor
frees merged phase worktrees (per the owner's answer); and the lead skill says how a phase's worker is chosen. Each
of the ten child rows meets its own Done when, with one owning proof each.

## Acceptance criteria

1. [core] While every lead slot is full, a wake whose unhandled events are capacity kinds only runs `close_finished`
   and the keeper but not admission, and writes one span with outcome `held-max-leads` for the wake, never one
   `nothing-admissible` span per held plan; when a lead slot frees, the next tick admits a ready plan. Owning tests
   in `packages/supervision/rust/tests/wake.rs` (p-bzx55qofsm).
2. [core][live-proof: supervisor] A 24-hour window on an activated release that carries criterion 1, counted through
   the measurement door of plan `261219-2355-measure-supervisor-wakes-true-false`, shows nothing-admissible wakes
   well under half of all wakes, with lane-freed still admitting within one tick (p-bzx55qofsm).
3. [core] A plan whose phase status facts in the work-item record leave only `parked` phases unfinished yields no
   lead need, even when the trunk render still shows those phases `draft`; owning test in
   `packages/supervision/rust/tests/sources.rs` (p-f7i2dktbjg).
4. [core] `fgos supervisor plans --json` gives a `headName` taken from the plan's recorded lead role when one is
   recorded, and the derived name only when none is; owning test in `packages/supervision/rust/tests/portfolio.rs`
   (p-ab53wmeaho).
5. [core] A supervisor tick closes a `running` head ticket whose recorded runner is judged dead as `failed` with code
   `runner-gone`, leaves a ticket whose runner is alive, unrecorded or unjudged untouched, and a head with only such
   a closed ticket is no longer Busy; owning tests in `packages/run-supervisor/rust/src/head_ticket.rs` (pure close)
   and `apps/fgos/src/wiring/supervision.rs` (tick) (p-rw2ehwhro4).
6. [core] `fgos session type <head>` is allowed when an open event's subject is that head's role followed by a
   `:<step>` suffix (an idle nudge), and still refused for an event naming another head; owning case in
   `apps/fgos/tests/supervision_verbs.rs` (p-qwkcyaplwe).
7. [core] Claude CLI 2.1.353 is pinned from a real idle frame (fixture plus vector), and `mailbox --wake` reads the
   Claude typed-nudge versions from the same list `session type` uses, so the two can no longer drift; owning tests in
   `packages/session-host/rust/tests/typed_wake.rs` and the mailbox adapter tests (p-7r4yxkqx3e).
8. [core][live-proof: supervisor] On an activated release carrying criterion 7, `fgos session type` and
   `fgos mailbox send --wake` each reach an idle lead running the installed Claude CLI; recorded with the event ids
   in `reports/live-proof.md` (p-7r4yxkqx3e).
9. [core] `npm run build:skills` fails with a named error when the activated host refuses the
   `.fgos/instructions/effective/rules.json` it just compiled, and passes when that host reads it; owning test in
   `test/setup/instruction-projections.test.mjs` (p-z6j6jvmlk5).
10. [core] Per the answer to q-dx3msof2gg: (A) the supervisor's `worktree remove --delivered-to` row allows `main` and
    a `<slug>/plan` branch and still refuses any other value, tested in `packages/session-host/rust/tests/permissions.rs`
    and `forwarder.rs`; or (B) `core/instructions/ready-plan-runs-unattended.md` says the supervisor removes phase
    worktrees only after the plan lands (p-xj5x3zyncm).
11. [core] `core/skills/fgos-lead/SKILL.md` states that a lead hands every phase to a worker, takes the capability
    from the phase file's `Capability:` line and the executor only from `fgos dispatch decide`, and never implements a
    phase itself; the renders are regenerated and `test/setup/skill-wrappers.test.mjs` passes (p-56oslt7ejt).
12. [core][live-proof: supervisor] One recorded lead run on the activated release shows a phase handed to a worker
    chosen by that rule (the run's capability equals the phase file's), named in `reports/live-proof.md`
    (p-56oslt7ejt).
13. [debt-ok] The keeper's Idle verdict records its reason (`at-cap`, `no-order`, ...) on the supervisor record the
    keeper tick already writes, so a live check can tell why no planner started; owning test beside
    `standing_order_source.rs` (p-7b6bx27ggp).
14. [core][live-proof: supervisor] On the activated release: one hourly review's findings appear on
    `fgos supervisor queue`, and one keeper tick under the lead cap starts the planner of the standing order's next
    step; both with event ids in `reports/live-proof.md` (p-7b6bx27ggp).

## Non-goals

- The rows the parent left out: p-lfvyehvvx7, p-sdwybf7yre, p-r3qqgwtcai.
- Measuring wakes: plan `261219-2355-measure-supervisor-wakes-true-false` owns the measurement door; criterion 2 uses
  it and adds none.
- Following the installed CLI version automatically: a version is tested only from a real frame (the row's
  first branch of Done when is taken).
- The lead's own worktree-remove and push grants: plan `261220-0011-head-grants-and-confinement-gaps` phase 07.
- The "unknown-item" refusal on plan 261217-2011's phases (a work-item door path, not the keeper).
- A `verify.checks` entry or any other protected-config change; any change to the land door, which runs no
  verification by design.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Admission skipped and one hold span per wake while lead slots are full | supervision | inside `wake.rs`; survivor: `admit_ready`'s hold; no new event kind |
| Phase statuses of a plan overlaid from the work-item record | work-item | the record stays the one authority for status; `plan_on_record` extended, no second reader |
| `headName` from the recorded lead | supervision | survivor: `head_name` as the fallback only |
| Dead-runner ticket close on the tick | run-supervisor | pure close in `head_ticket.rs`; liveness by `process` (`judge_here`), reused, never copied |
| `names_session` accepts `<role>:<step>` subjects | supervision | extends `names_session`; no new door |
| One Claude tested-version list | agent-protocol | survivor: `terminal/claude.rs`; retired: `typedNudges.claude.versions` in `packages/mailbox/contracts/adapters.v1.json` |
| Compiled rules read back by the activated host | agent-context-engine/effective-rules.v1 | inside `compileRuleSet`; reuses an existing host read route, no new verb |
| Supervisor `--delivered-to` values | session-host/head-permissions.v1 | row change only, per q-dx3msof2gg; matcher from plan 261220-0011 |
| Keeper Idle reason recorded | supervision | on the existing supervisor record; no new kind |
| Lead worker choice (skill text) | supervision | doctrine only; capability routing rules unchanged |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [The keeper sees a park at once and names a lead as recorded](phase-01-parked-phases-and-head-name.md) | - | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/rust/tests/portfolio.rs, changelog.d/keeper-reads-recorded-parks.md | draft |
| 02 | [A wake with every lead slot full records one hold](phase-02-wake-while-lead-slots-full.md) | - | packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, changelog.d/wake-lead-slots-full.md | draft |
| 03 | [The keeper's idle verdict says why](phase-03-keeper-idle-reason.md) | - | packages/supervision/rust/src/standing_order_source.rs, packages/supervision/rust/tests/standing_order_source.rs | draft |
| 04 | [Dead-runner tickets close; a nudge event lets the supervisor type](phase-04-tickets-and-nudge-target.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/run-supervisor/rust/src/head_ticket.rs, packages/run-supervisor/rust/tests/head_relay.rs, changelog.d/dead-runner-tickets-and-nudge-target.md | draft |
| 05 | [One tested Claude version list, pinned at the installed CLI](phase-05-claude-tested-versions.md) | - | packages/agent-protocol/rust/src/terminal/claude.rs, packages/agent-protocol/contracts/fixtures/terminal/claude/**, packages/session-host/rust/tests/typed_wake.rs, packages/mailbox/contracts/adapters.v1.json, packages/mailbox/rust/store/src/adapters/mod.rs, packages/mailbox/rust/store/tests/nudge_typed.rs, changelog.d/claude-tested-versions.md | draft |
| 06 | [A rules file the activated host refuses never lands](phase-06-rules-readback.md) | - | scripts/lib/instruction-projections.mjs, test/setup/instruction-projections.test.mjs, changelog.d/rules-readback.md | draft |
| 07 | [The supervisor frees merged phase worktrees](phase-07-supervisor-phase-worktree-remove.md) | - | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/session-host/rust/tests/forwarder.rs, core/instructions/ready-plan-runs-unattended.md | draft |
| 08 | [The lead skill says how a phase's worker is chosen](phase-08-lead-worker-choice.md) | - | core/skills/fgos-lead/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, docs/platform/supervision/spec.md | draft |
| 09 | [Integration: combined gate and live proofs](phase-09-integration.md) | 01, 02, 03, 04, 05, 06, 07, 08 | plans/261220-0028-supervisor-and-lead-self-driving/reports/** | draft |

Phases 01 to 08 have disjoint footprints and run in parallel; phase 07 is parked on its owner question and on plan
`261220-0011-head-grants-and-confinement-gaps` landing its value matcher. Phase 09 runs the closing gate on the
plan branch, lands it, and later records the live proofs. Implementation phases dispatch capability
`code:implement`; phase 09 uses `code:test`.

Overlaps with other draft plans (advice, met at land): `apps/fgos/src/wiring/supervision.rs` with
261220-0011 phase 03; `apps/fgos/tests/supervision_verbs.rs` and `head-permissions.v1.json` with
261219-2355 phase 1; `head-permissions.v1.json`, `core/skills/fgos-lead/SKILL.md` and the skill renders with
261220-0011 phase 07. The edits touch different rows and sections.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| affected tests per phase | fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403 | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --branch supervisor-and-lead-self-driving/plan | lead |
| release carrying the plan, for the live proofs | fgos release run | supervisor |
| count wakes over the live window (criterion 2) | fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.trigger --by fgos.supervisor.outcome --agg count --since <start> --until <end> | supervisor |
| remove delivered worktrees at close | fgos worktree remove <path> --delivered-to main | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Widened supervisor grant: `worktree remove --delivered-to <slug>/plan` (phase 07) | q-dx3msof2gg |

### Split

Parallel by child row and file boundary (eight implementation phases in one wave, one integration phase, one land);
no staged release, since each change is small and reverted by reverting the one land commit. The live proofs are
named follow-ups recorded at close, never a hold on `done`.

## Owner questions

- q-dx3msof2gg: Let the supervisor remove a clean phase worktree already merged into its plan branch
  (`--delivered-to <slug>/plan`)? (phase 07, grant; no default)

## Outstanding questions

- q-dx3msof2gg: Let the supervisor remove a clean phase worktree already merged into its plan branch?

## Risks and rollback

- Phase 02 skips admission while lead slots are full: a ready plan could wait if no event follows the freeing of a
  slot. Proof point for validating: a test where a lead's plan closes (slot frees) and the next tick admits the held
  plan with no `lane-freed` event.
- Phase 01 makes the record's phase status win over the trunk render: a phase fact the record lacks falls back to
  the file, so plans with no phase facts behave as today.
- Phase 04 closes tickets on a `dead` verdict only, never on `unjudged` or `unrecorded`, so a runner on another
  machine or with no identity is never closed by mistake.
- Phase 05 pins a version from a real frame; a wrong frame would let typing reach a busy composer. The session-host
  gate (idle, empty, dialog-free) still guards every type.
- Phase 06 adds a host call to `npm run build:skills`; with no activated host and no `FGOS_HOST_BIN` the compile
  already refuses by name, so the read-back adds no new failure mode there.
- Rollback: the plan lands as one merge of its plan branch; revert that commit. No phase changes state outside the
  repository before it lands.
