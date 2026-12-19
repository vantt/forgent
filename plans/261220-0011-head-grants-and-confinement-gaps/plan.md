---
contract: plan-v1
title: "Head grants and confinement gaps: the verbs and paths a head needs but its grant or cage refuses"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261220-0011-head-grants-and-confinement-gaps/**
  - test/live/head-grant-probe.live.mjs
  - apps/fgos/src/wiring/can_i.rs
  - apps/fgos/tests/**
  - apps/fgos/src/main.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/**
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/run-supervisor/contracts/head-request.v1.json
  - apps/fgos/src/wiring/supervision.rs
  - docs/platform/run-supervisor/spec.md
  - scripts/run-tests.mjs
  - scripts/lib/git-addon-stage.mjs
  - scripts/lib/native-door.mjs
  - test/git/native-load.test.mjs
  - test/scripts/run-tests.test.mjs
  - docs/platform/agent-confinement/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/seat-binding/spec.md
  - scripts/project-agents.mjs
  - test/scripts/project-agents.test.mjs
  - .claude/agents/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/**
  - packages/git/rust/**
  - apps/fgos/src/wiring/git_housekeeping.rs
  - core/skills/fgos-lead/SKILL.md
  - domains/coding/AGENTS.md
  - domains/coding/compiled.json
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - packages/questions/**
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/head_questions.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - docs/platform/identity/spec.md
  - docs/platform/questions/spec.md
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/head_session/**
  - apps/fgos/src/wiring/session_write_publish.rs
  - docs/platform/session-host/spec.md
  - core/skills/fgos-secretary/SKILL.md
  - changelog.d/**
source:
  - p-hfcsr32zyt
  - p-4kok5xzswe
  - p-dmuwwx53qu
  - p-24hbfnvlnd
  - p-t6poctxken
  - p-o5q6hc72m7
  - p-f3vvnxyd43
  - p-sqoycz664j
  - p-vukyn5cg3p
  - p-kh3wz44afb
  - p-truxvrpyto
  - p-2dhz7ghfux
  - p-sozeraj6zq
  - p-bazzipipk5
created: 2026-12-20
---

# Head grants and confinement gaps

Bound row: `p-hfcsr32zyt` (owner via the secretary, 2026-12-19): group the thirteen child rows of "a head lacks a
power or door it should have, or a probe disagrees with the grant table" into one plan. The row says to keep the plan
`draft`; the planner does not set it `ready` (the supervisor of fg-server would admit it). Design rows the parent left
out (p-nqftk5hypy, p-oqs75qwyco, p-2wb2lfgky3, p-yd5xulzrqm) stay out.

Facts checked on main at `c03ada2141` before writing (the starting point of each phase file):

- `fgos can-i <argv>` outside a head already answers locally (commit `cc89d7b47f`, `apps/fgos/src/wiring/can_i.rs`):
  `fgos can-i backlog add` answers `allow`. Row p-24hbfnvlnd needs a proof and a close, not a fix.
- The secretary's seat setting is already in `.fgos/config.yaml` (`seat.personas.secretary`: `tier: standard`,
  `pool: claude`, commits `e9f6ca0f23`, `c1d969fa76`). Row p-sozeraj6zq needs its cause written down and the owner
  told where the setting lives, not new code.
- The head-grant probe (`test/live/head-grant-probe.live.mjs`) has no planned call for `session save`,
  `release check` and `supervisor widen`, and calls `watcher tune --set enabled=1`, a key `supervision.rs` lists in
  `UNTUNABLE`.
- `apps/fgos/tests/git_recover_confirm_dead.rs` `as_own_writer` removes `FGOS_CONFINED` but not
  `FGOS_HEAD_REQUEST_SOCKET`.
- The host serves only `internal head-relay` / `head-ticket` / `head-questions` (`apps/fgos/src/main.rs`); the old
  route name `head-request` falls through to the holder-lock router.
- A head's request frame is capped at 64 KiB (`go_channel::MAX_FRAME_BYTES`); the board log
  `plans/261017-1313-fgos-platform-program-board/log.md` is 1.5 MB, so `session write` of it can never fit.
- The lead skill tells the lead to run `fgos worktree remove <path> --delivered-to <plan slug>/plan`
  (`core/skills/fgos-lead/SKILL.md`), and `fgos can-i` for the lead answers `ask` (no row). The supervisor row allows
  only `--delivered-to main`.
- The coding doctrine (`domains/coding/AGENTS.md`, "Refresh against the target") rebases the plan branch; no head row
  grants a force-with-lease push. `packages/git/rust/src/publication.rs` already builds a `--force-with-lease` push.
- `fgos release run` is served only through a head's socket (its help says so).

## Outcome

Every head can do, through a door, the work its doctrine gives it, and the three views of what a head may do agree:
the permission table `packages/session-host/contracts/head-permissions.v1.json`, `fgos can-i`, and the live grant
probe. Each of the thirteen child rows meets its own Done when, and every widened grant carries an answered owner
question.

## Acceptance criteria

1. [core] The grant probe has a planned call (or a named "not called" reason) for every policy verb and uses a tunable
   watcher key; its offline self-test passes: `node --test test/live/head-grant-probe.live.mjs` (p-dmuwwx53qu).
2. [core] `fgos can-i <argv>` outside a head answers from the table for `FGOS_HEAD_PERSONA`, and says no persona
   applies when none is set; an owning test in `apps/fgos/src/wiring/can_i.rs` covers both (p-24hbfnvlnd).
3. [core] No test under `apps/fgos/tests` sends a request to a live head socket: every fixture that spawns `fgos` as a
   non-head caller removes `FGOS_HEAD_REQUEST_SOCKET`; `cargo test -p fgos --test git_recover_confirm_dead` passes
   with the variable set to a dead socket path (p-truxvrpyto).
4. [core] A head started on a release that calls `internal head-request` gets a refusal that says the head must be
   restarted, `fgos slots` (or the supervisor's session list) marks heads whose release differs from the active one,
   one test covers the old route name, and `docs/platform/run-supervisor/spec.md` section 7 states it (p-2dhz7ghfux).
5. [core] `npm test -- test/scripts/check-decision-citation-drift.test.mjs` passes with `.fgos/runtime` read-only
   (owning test in `test/scripts/run-tests.test.mjs` or `test/git/native-load.test.mjs`), and a run in which no test
   ran exits non-zero (p-sqoycz664j).
6. [core][live-proof: supervisor] On an activated release that carries criterion 5, the npm smoke is rerun in a
   confined supervisor head and a confined secretary head, `fgos mailbox send` goes both ways between them, and the
   after table in `plans/261124-1853-confinement-to-rust/reports/integration.md` is updated (p-sqoycz664j).
7. [core] `docs/platform/packaging-distribution/spec.md` names the path that starts a release when no head is alive
   (p-f3vvnxyd43).
8. [core] `docs/platform/seat-binding/spec.md` states why the secretary bound gemini on 2026-11-18 and which config
   key now makes it bind claude standard, with `fgos config explain seat.personas.secretary` as evidence
   (p-sozeraj6zq).
9. [core] `test/scripts/project-agents.test.mjs` fails when a committed `.claude/agents/*.md` the generator owns
   differs from `scripts/project-agents.mjs` output; the generator writes no `model:` line (p-bazzipipk5).
10. [core] The lead's cleanup of a delivered phase worktree and the lead's push of its rebased plan branch each go
    through a door the permission table and the doctrine agree on, per the answers to q-ids listed under Owner
    questions; `fgos can-i` answers the same as the table for each argv, tested in
    `packages/session-host/rust` (p-t6poctxken, p-o5q6hc72m7).
11. [core] Per the answer to the traceability question, an agent outside a head session can run `fgos backlog add`
    and `fgos questions answer` through the secretary's door, every answer records who wrote it and on whose word,
    an owning test covers a non-head agent doing each, and `docs/platform/identity/spec.md` and
    `docs/platform/questions/spec.md` match (p-4kok5xzswe).
12. [core] A confined supervisor can add one line to the board log through a door, and any remaining
    `request-too-large` refusal names the limit it hit, with an owning test (p-kh3wz44afb).
13. [core] The cause of the secretary not seeing a scratchpad file the shaper sees is named from each persona's cage
    in `docs/platform/agent-confinement/spec.md`, with the owner's rule for owner-named files, and
    `core/skills/fgos-secretary/SKILL.md` says what she does when a named file is not reachable (p-vukyn5cg3p).
14. [core][live-proof: supervisor] In a confined supervisor and a confined secretary head on the activated release,
    `test/live/head-grant-probe.live.mjs` ends with no failed row, and its answers match `fgos can-i` for every verb
    this plan touched (p-hfcsr32zyt, p-dmuwwx53qu).

## Non-goals

- The design rows the parent row left out: p-nqftk5hypy, p-oqs75qwyco, p-2wb2lfgky3, p-yd5xulzrqm.
- Any grant not named by a child row. No new persona.
- Pinning a model in agent definitions (capability routing: the seat is Seat Binding's answer), which also settles the
  open half of p-bazzipipk5 without an owner question.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Planned probe calls and tunable key (test only) | agent-confinement | no new code; the probe already owns the list |
| `can-i` no-persona answer | host-runtime | extends `apps/fgos/src/wiring/can_i.rs`; no new door |
| Test fixtures drop `FGOS_HEAD_REQUEST_SOCKET` | run-supervisor/head-request.v1 | client contract already names the variable |
| Old route name `internal head-request` answers a restart refusal; stranded-head mark | run-supervisor/head-request.v1 | survivor: head-relay; retired: the route name `head-request` (refused, never served) |
| Node test runner under a read-only `.fgos/runtime` | agent-confinement | fix inside `scripts/run-tests.mjs` / `scripts/lib/git-addon-stage.mjs` |
| Release path with no head alive (documentation) | session-host | docs only |
| Seat cause write-up (documentation) | seat-binding | docs only |
| Agent definition drift check | agent-confinement | extends `test/scripts/project-agents.test.mjs` |
| Lead rows for worktree cleanup and plan-branch push | session-host/head-permissions.v1 | push reuses `packages/git/rust/src/publication.rs`; survivor: that publication path |
| Non-head writer for backlog add and questions answer | questions | the secretary's door, widened; no second door |
| One-line board log write under the frame cap | session-host | extends `session write`; shape per the owner answer |
| Owner-named file rule for the secretary (documentation) | agent-confinement | docs and skill only |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [Probe planned calls and can-i outside a head](phase-01-probe-and-can-i.md) | - | test/live/head-grant-probe.live.mjs, apps/fgos/src/wiring/can_i.rs, changelog.d/head-grant-probe-calls.md | draft |
| 02 | [Test fixtures never reach a live head socket](phase-02-fixture-socket-env.md) | - | apps/fgos/tests/** | draft |
| 03 | [A stranded head is told to restart](phase-03-stranded-head-route.md) | - | apps/fgos/src/main.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/**, packages/run-supervisor/contracts/head-request-refusals.v1.json, packages/run-supervisor/contracts/head-request.v1.json, apps/fgos/src/wiring/supervision.rs, docs/platform/run-supervisor/spec.md, changelog.d/stranded-head-restart.md | draft |
| 04 | [Node tests run in a confined head](phase-04-confined-node-tests.md) | - | scripts/run-tests.mjs, scripts/lib/git-addon-stage.mjs, scripts/lib/native-door.mjs, test/git/native-load.test.mjs, test/scripts/run-tests.test.mjs, changelog.d/confined-node-tests.md | draft |
| 05 | [Release with no head alive, and the secretary seat cause](phase-05-release-path-and-seat-cause.md) | - | docs/platform/packaging-distribution/spec.md, docs/platform/seat-binding/spec.md | draft |
| 06 | [Agent definitions match their generator](phase-06-agent-definition-drift.md) | - | scripts/project-agents.mjs, test/scripts/project-agents.test.mjs, .claude/agents/** | draft |
| 07 | [Lead cleanup and plan-branch push doors](phase-07-lead-cleanup-and-push.md) | - | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/**, packages/git/rust/**, apps/fgos/src/wiring/git_housekeeping.rs, core/skills/fgos-lead/SKILL.md, domains/coding/AGENTS.md, domains/coding/compiled.json, .agents/skills/**, plugins/fgOS/skills/**, changelog.d/lead-cleanup-and-push.md | draft |
| 08 | [Any agent adds a row and records an owner answer](phase-08-non-head-rows-and-answers.md) | - | packages/questions/**, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/head_questions.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, docs/platform/identity/spec.md, docs/platform/questions/spec.md, changelog.d/non-head-rows-and-answers.md | draft |
| 09 | [One board-log line from a confined head](phase-09-board-log-line.md) | 02 | apps/fgos/src/routing.rs, apps/fgos/src/wiring/head_session/**, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, docs/platform/session-host/spec.md, changelog.d/board-log-line.md | draft |
| 10 | [Owner-named files the secretary cannot reach](phase-10-secretary-named-file.md) | 07 | docs/platform/agent-confinement/spec.md, core/skills/fgos-secretary/SKILL.md, .agents/skills/**, plugins/fgOS/skills/** | draft |
| 11 | [Integration: combined gate and grant agreement](phase-11-integration.md) | 01, 02, 03, 04, 05, 06, 07, 08, 09, 10 | plans/261220-0011-head-grants-and-confinement-gaps/reports/** | draft |

Phases 01 to 08 run in parallel; 09 waits for 02 (both write under `apps/fgos/tests`), 10 waits for 07 (both
regenerate the skill renders `.agents/skills/**` and `plugins/fgOS/skills/**`). Each phase that writes code names
its owning tests; every implementation unit dispatches capability `code:implement`; phase 11 uses `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| affected tests per phase | fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --branch head-grants-and-confinement-gaps/plan | lead |
| live re-measure after the release (criteria 6, 14) | fgos release run | supervisor |
| remove delivered worktrees at close | fgos worktree remove <path> --delivered-to main | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New lead grant: `worktree remove --delivered-to <own plan branch>` (phase 07) | q-u4vrdmzgfv |
| New lead door or doctrine change for pushing a rebased plan branch (phase 07) | q-ywuqxeqprt |
| Who may write an owner answer outside a head, and how it stays traceable (phase 08) | q-bxmxnspogs |
| A one-line write form for `session write`, a new mechanism (phase 09) | q-sykfwliuxq |
| Whether an owner-named file outside the secretary's cage must become readable (phase 10) | q-yn3yvgjer4 |

### Split

Parallel by child row and file boundary (eleven phases, one land at the end of the last wave); no staged release,
since each change is small and reversible by reverting the one land commit.

## Owner questions

Asked together on 2026-12-20; phases 01 to 06 do not wait on any of them.

- q-u4vrdmzgfv: Let the lead remove its own merged phase worktrees (worktree remove --delivered-to <plan>/plan)? (phase 07, grant)
- q-ywuqxeqprt: Give the lead a door that force-pushes (with lease) only its own rebased plan branch? (phase 07, grant)
- q-bxmxnspogs: Any agent may record your answer to a question: must it name where you said it (--on-word-of)? (phase 08, grant)
- q-sykfwliuxq: Board log too big for session write: add a one-line insert form, or split the log by month? (phase 09; default A on 2026-12-22 08:00 Saigon)
- q-yn3yvgjer4: A file you name outside the project: should the secretary's cage open your Claude scratchpads? (phase 10, sandbox)

## Outstanding questions

- q-u4vrdmzgfv: Let the lead remove its own merged phase worktrees?
- q-ywuqxeqprt: Give the lead a force-with-lease door for its own plan branch?
- q-bxmxnspogs: Must an agent-recorded owner answer name where the owner said it?
- q-sykfwliuxq: One-line insert form of session write, or split the board log by month?
- q-yn3yvgjer4: Should the secretary's cage open the owner's Claude scratchpads?

## Risks and rollback

- Widening a grant is a trust boundary: every widened row waits for its answered question; phases 07 to 10 stay
  `parked` on their question while 01 to 06 run.
- Phase 03 changes what a stranded head sees during an activation; a wrong refusal could stop a live lead. Its test
  covers the old name against the new host; the refusal changes nothing in a store.
- Phase 04 touches the Node test runner every head uses; its own test plus the affected tests guard it.
- Rollback: the plan lands as one merge of its plan branch; revert that commit. No phase changes state outside the
  repository before it lands.
