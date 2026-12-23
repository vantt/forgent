---
contract: plan-v1
title: "A planner or shaper asks before its end state, has its plan read by another reader, then finishes and closes itself"
status: ready
blockedBy:
  - 261222-1321-free-agent-slots-per-machine
footprint:
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - docs/platform/work-state/spec.md
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/tests/head_relay.rs
  - apps/fgos/tests/head_session.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/run-supervisor/contracts/internal-route.run-supervisor.v1.json
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_relay.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/wake.rs
  - test/live/head-grant-probe.live.mjs
  - docs/platform/session-host/spec.md
  - docs/platform/supervision/spec.md
  - domains/coding/rust/src/plan/read.rs
  - domains/coding/rust/src/plan/rules.rs
  - domains/coding/rust/tests/plan_check.rs
  - core/skills/_shared/plan-contract.md
  - domains/coding/skills/fgos-coding-validating/SKILL.md
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - domains/coding/skills/fgos-coding-shaping/SKILL.md
  - core/skills/fgos-shaping/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/agents/planner.yaml
  - core/agents/shaper.yaml
  - core/instructions/ready-plan-runs-unattended.md
  - packages/agent-start-context/goldens/opening/**
  - packages/git/contracts/mutation-census.v1.json
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/platform/architecture-map.md
  - changelog.d/261222-1805-approve-then-finish.md
  - plans/261222-1805-approve-then-finish/**
source:
  - p-twnnonlbe4
  - p-oz6lade6na
  - p-unpyojnzjr
created: 2026-12-22
base: b9facf252cc916222e9cd27660ac8ca9679c57bd
---

# A planner or shaper asks before its end state, then finishes and closes itself

## Outcome

A planner or a shaper goes through one ending, in this order:

1. The text lands (`draft` plan, or a discussion that is still open).
2. For a normal plan, a reader that did not write it checks it against reality, and every finding gets a disposition.
3. The head asks the owner whether to move it to `ready` or `settled`. The question waits in the question store and holds
   up nothing else. Without the owner's `Approve`, the door refuses the end state, so nothing downstream starts.
4. After approval the head sets the state, then runs `fgos session finish`. That call refuses while anything is
   outstanding. Otherwise it prints one `FINISHED` line, and the host closes the pane and removes the landed worktree.
   The owner is not asked again.

## Facts this plan rests on

Read on main at `b9facf252c`.

- **Why the shaper could not close itself.** `fgos can-i session stop shaper --name x` answers `ask`: no row matches. The
  relay behind it already lets a head stop itself (`packages/run-supervisor/rust/src/head_request.rs`, `session stop`),
  but it also lets it stop any planner or lead of the project. A plain `session stop` grant would therefore be too wide.
- **How others closed.** The supervisor or the owner stopped them. The wake close step (`close_finished` in
  `packages/supervision/rust/src/wake.rs`) stops an idle planner once its plan has landed as `draft` or `ready`; it has no
  rule for shapers. With an approval step, that same rule would close a planner that is waiting for the owner.
- **The pattern to reuse.** `supervisor done` ends its caller safely: the relay answers, then a detached
  `internal head-ticket --stop-self` waits for the route to exit and runs `session stop`.
- **The worktree.** Land keeps it with `worktree-live-cwd-preserved` while a process stands in it
  (`packages/git/rust/src/worktree.rs`). `fgos worktree remove --delivered-to` already proves that a worktree is clean and
  delivered, and the keeper's `worktree-delivered` rule removes leftovers after its idle floor.
- **The end-state door.** `backlog set plan:<dir> --status ready` runs `check_ready` in
  `apps/fgos/src/wiring/backlog_host.rs`. `discussion:<id> --status settled` has no check. There is a second way
  in: the checkpoint reads a landed plan or discussion file back and records its changed `status`
  (`backlog_checkpoint.rs`, `set_artifact`), under the checkpointer's name. Some discussions did land with a hand-written
  `status: settled`.
- **Waiting planners take planning seats.** At most two leads and planners together let a new planner start
  (`PLAN_CAP`, `packages/supervision/rust/src/standing_order_source.rs`). Of 167 owner answers since 2026-12-08, half
  came within 0.7 hours, 90% within 13.5 hours, and the slowest took 39.9 hours (measured by the reader).
- **Plan `261222-1321-free-agent-slots-per-machine` is running** and changes the same wake and seat code, so this plan
  waits for it.

## Acceptance criteria

1. [core] A planner or shaper head is refused `end-state-not-approved` on
   `backlog set plan:<dir> --status ready` and `backlog set discussion:<id> --status settled` unless the owner chose
   `Approve` on the newest approval question about that artifact. A landed file cannot carry those statuses into the
   record either. Nothing is written on a refusal, so nothing downstream starts. Owning tests:
   `apps/fgos/tests/backlog_door.rs`, and `apps/fgos/tests/backlog_checkpoint.rs` for the landed file.
2. [core] `fgos session finish` ends only the caller's own session. It refuses `finish-outstanding`, naming each
   outstanding thing, and otherwise prints one line starting with `FINISHED`. The stop starts only after that answer.
   Owning test: `packages/run-supervisor/rust/tests/head_relay.rs`.
3. [core] `fgos can-i session finish` answers `allow` for planner and shaper, and `session stop` still answers `ask` for
   both. Test: `packages/session-host/rust/tests/permissions.rs`.
4. [core] After the session ended, its linked worktree is removed when it is clean and delivered to the trunk, and kept
   otherwise. Test: `apps/fgos/tests/head_relay.rs`.
5. [core] The supervisor's wake no longer closes a planner because its plan landed; it still closes the lead of a `done`
   plan. A planner waiting for approval does not count toward the planner cap, so another planner can start. Tests:
   `packages/supervision/rust/tests/wake.rs` and `apps/fgos/tests/supervision_verbs.rs`.
6. [core] `fgos coding plan check --as ready` fails a normal plan created on or after 2026-12-23 that has no
   `Reality check` section, an unnamed reader, no worst case, no list of what was not checked, or a finding without a
   disposition. A `lane: fast` plan is not asked for it. Test: `domains/coding/rust/tests/plan_check.rs`.
7. [core] The planning skill's path without a claimed item names the reality check between the landed draft and the
   approval question. The validating skill's checklist for it covers: replaying a formula or threshold on existing
   measurements; comparing each core criterion with the source text; where each new write runs and proof that it can
   write there; and phase size. The approval question must state the worst case and what was not checked. Check: read `domains/coding/skills/fgos-coding-planning/SKILL.md` and
   `domains/coding/skills/fgos-coding-validating/SKILL.md`.
8. [core][live-proof: supervisor] On the activated release, one real shaper or planner goes from approval to a closed
   pane, with its worktree removed and no second owner question.

## Non-goals

- Approval for fast-lane plans, which the supervisor renders, or for states set by the supervisor, the secretary or a
  person. The rows name planners and shapers only.
- Approval for a `paused` discussion: it starts nothing downstream.
- A general self-stop for leads, coaches or the secretary.
- Accepting an answer that the shaper typed in itself. The owner answers through the asking session's own prompt, the
  secretary, the dashboard or a terminal.
- Detecting that a text changed after its approval.
- Letting the planner record plan defects as metrics (`p-uo7fhtt4lg`). Findings live in the plan until that is granted.
- A second validating skill, or a new question type: the approval uses the existing question fields.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Owner approval check on `ready` and `settled` | work-item | at: apps/fgos/src/wiring/backlog_host.rs; next to `check_ready` |
| `session finish` grant row | session-host/head-permissions.v1 | planner and shaper only |
| `session finish` relay rule | run-supervisor | at: packages/run-supervisor/rust/src/head_relay.rs; survivor: `supervisor done`'s detached self-stop, now shared; retired: none |
| Wake close step without planners; cap without waiting planners | supervision | at: packages/supervision/rust/src/wake.rs; survivor: `session finish`; retired: the planner branch of `close_finished` |
| `Reality check` rule of the plan check | coding-domain | at: domains/coding/rust/src/plan/rules.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Owner approval before the end state](phase-01-owner-approval-before-end-state.md) | - | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/work-item/contracts/backlog-door.v1.json, docs/platform/work-state/spec.md | 1 | draft |
| 2 | [Session finish closes the pane and worktree](phase-02-session-finish.md) | - | apps/fgos/src/routing.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/head_session.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/contracts/head-request-refusals.v1.json, packages/run-supervisor/contracts/internal-route.run-supervisor.v1.json, packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/host-runtime/contracts/command-manifest.json, test/live/head-grant-probe.live.mjs, docs/platform/session-host/spec.md | 1 | draft |
| 3 | [A waiting planner stays open and blocks no other planning](phase-03-waiting-planner.md) | 2 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, docs/platform/supervision/spec.md | 2 | draft |
| 4 | [Reality check before ready](phase-04-reality-check-before-ready.md) | - | domains/coding/rust/src/plan/read.rs, domains/coding/rust/src/plan/rules.rs, domains/coding/rust/tests/plan_check.rs, core/skills/_shared/plan-contract.md, domains/coding/skills/fgos-coding-validating/SKILL.md | 1 | draft |
| 5 | [Skills and rules use the new ending; integration](phase-05-skills-rules-integration.md) | 1, 2, 3, 4 | domains/coding/skills/fgos-coding-planning/SKILL.md, domains/coding/skills/fgos-coding-shaping/SKILL.md, core/skills/fgos-shaping/SKILL.md, core/skills/fgos-supervisor/SKILL.md, core/agents/planner.yaml, core/agents/shaper.yaml, core/instructions/ready-plan-runs-unattended.md, packages/agent-start-context/goldens/opening/**, packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, docs/platform/architecture-map.md, changelog.d/261222-1805-approve-then-finish.md | 3 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New grant: planner and shaper may end their own session (`session finish`) | q-i2257hr52a |
| Changed standing rule: a planner's plan needs the owner's approval before `ready`, where `ready-plan-runs-unattended` says none is needed | q-i2257hr52a |

### Split

Everything lands together at the end of wave 3, because an approval step without the changed wake rule would let the
supervisor close planners that are waiting. Reverting the one land undoes it; the plan migrates no stored data.

## Owner questions

- q-i2257hr52a: approve this plan as `ready`, including the two items above.

## Risks and rollback

- **More waiting.** Every normal plan and every discussion now waits for one owner answer. The owner ordered this in
  `p-oz6lade6na`. The question never takes a default, and other work goes on.
- **A waiting pane still costs a seat on the machine.** It no longer blocks the project's planner cap, but its process
  and its machine-wide agent seat stay in use until the owner answers: 13.5 hours at the 90th percentile. The owner
  question offers the alternative of closing it while it waits.
- **Text changed after approval is not detected.** The skill tells the head to ask again after a change to the outcome,
  the criteria or the footprint; the door does not compare texts.
- **A head that never calls `finish` stays open.** The existing `session-idle` event still brings it to the supervisor,
  who may stop it.
- **Skills render before the release is activated.** Until then the running host does not know `session finish`; the
  skill tells the head to stop there and raise `coordination-help`, as today.
- **Rollback.** Revert the plan's land and activate the previous release.

## Reality check

Reader: a fresh agent that did not write the plan, 2026-12-22, by reading the code at `b9facf252c`; the planner confirmed
findings 1, 2, 3, 5 and 6 in the code.

Worst case: the owner answers after 40 hours, the slowest answer so far. The plan or discussion stays where it is and the
waiting head keeps one agent seat of the machine for that time. Other planners can still start while the machine has a
free seat.

Not checked: no test, build or live `finish` was run. Also open: whether `session stop` always ends every process
standing in the worktree before the removal runs; plans that are already `ready` when the new check is activated; clock
differences between machines; the full list of generated files.

| finding | disposition |
|---|---|
| 1. A landed file can carry `ready` or `settled` into the record; `import` cannot | accepted: phase 1 guards the checkpoint and drops the import clause; phase 5 lands discussions as `open` |
| 2. Planners waiting for approval fill the planner cap | accepted: phase 3 leaves them out of the cap. Closing them instead is offered to the owner, because the row says the pane closes only after the finished signal |
| 3. An old `Approve` outlives a later "no" | accepted: only the newest approval question counts, and it must be answered by the owner |
| 4. A shaper could approve its own work | accepted: `via: shaper` does not approve |
| 5. The caller check can fail open | accepted: phase 1 keys on the persona and refuses a forwarded head call whose persona is not resolved |
| 6. Phase 2 misses three files | accepted: added |
| 7. `finish` can refuse for ever | accepted: open questions are allowed on a settled discussion that lists them; a planner that ends without a plan raises `coordination-help` |
| 8. The question's worst case had no criterion | accepted: added to criterion 7 |
| 9. Wave 1 cannot be all green before regeneration | accepted: phases 1 to 4 name generated-file drift as the only allowed red |
| 10. Phase 2 is too large | accepted: the wake and cap work is now phase 3 |
| 11. The plan would not pass as `ready` yet | accepted: the question id and `base` are filled in before `ready` |
