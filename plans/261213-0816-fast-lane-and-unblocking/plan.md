---
contract: plan-v1
title: "Fast lane and unblocking: a small row runs as a one-phase plan through the lead door, question defaults apply at their deadline, confined workers regenerate and write inside the plan footprint, a lead that stops with phases left is seen at once"
status: done
priority: P0
blockedBy: []
base: 05af4367a8036875ea7eb8ef16d790ac19cb1f52
created: 2026-12-13
source:
  - plans/reports/audit-261213-0036-coding-domain-speed-audit.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-5-process.md
  - p-yncm5wec4t
footprint:
  - plans/261213-0816-fast-lane-and-unblocking/**
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - test/scripts/fixtures/fast-lane-plan/**
  - core/skills/_shared/plan-contract.md
  - core/instructions/ready-plan-runs-unattended.md
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/src/lib.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/Cargo.toml
  - packages/supervision/rust/tests/fast_lane.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/tests/portfolio.rs
  - src/cli/command-registry.mjs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - docs/platform/supervision/spec.md
  - packages/questions/contracts/**
  - packages/questions/rust/**
  - core/questions/definitions/question-defaulted.query.json
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/src/wiring/head_questions.rs
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/tests/questions_verb.rs
  - apps/fgos/tests/questions_hook.rs
  - apps/fgos/tests/questions_head.rs
  - apps/fgos/tests/authority.rs
  - docs/platform/questions/spec.md
  - core/skills/_shared/owner-communication.md
  - packages/execution/engine/src/unit_run/**
  - packages/execution/engine/src/confinement/policy/**
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/tests/confinement_policy.rs
  - apps/fgos/src/wiring/run.rs
  - apps/fgos/src/wiring/unit_run_host/**
  - packages/agent-context-engine/rust/src/**
  - packages/agent-context-engine/rust/tests/**
  - core/config-schema/runner.schema.yaml
  - core/config-standard/runner.yaml
  - docs/platform/agent-confinement/spec.md
  - domains/coding/AGENTS.md
  - domains/coding/task-specs/implement-item.md
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - core/watcher/README.md
  - .fgos/config.yaml
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - changelog.d/261213-0816-fast-lane-and-unblocking.md
  - packages/git/contracts/mutation-census.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - docs/platform/architecture-map.md
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - apps/fgos/src/wiring/authority_model_dir.rs
lead: head:lead-forgent-261213-0816-fast-l-09347
host: fg-server2-jdp2bv
---

# Fast lane and unblocking

The speed audit of 2026-12-13 (`plans/reports/audit-261213-0036-coding-domain-speed-audit.md`, process detail in
`.../audit-5-process.md`) found that a 30-minute change takes 3 to 8 hours: one 8-line change crossed 14 to 16
hand-offs, 6 to 8 agent sessions and 6 commits on main, and real work was 8 to 25 percent of the span. The owner chose
on 2026-12-13 (chat with the main session): **1A** a fast lane through the existing lead door, **3A (second half)**
owner questions apply their stated `parts.default` at their deadline except trust-boundary questions, **4A** confined
workers may run the land regenerate chain and write inside the plan's declared footprint, and the simplifications
`watcher.sessionIdleLimit` 5 to 2 and an event the moment a lead ends a turn with phases left. The questions in
`reports/question-1.json` to `question-3.json` put those choices on record before `ready`.

Mission: every mechanism here is used by any project that runs fgOS (mission #1 and #2); none is a fgOS-only
convenience. The fast lane cuts the wait of the project using fgOS, not the build time of fgOS.

**Prior art (before-touching-code).** `git log -S` finds no earlier fast lane, question deadline, self-widen or
turn-end event. Found and reused:

- The old Work store had a direct path for an item (`fgos take`/`pick`/`return`, `size: light`), frozen when the work
  item record replaced it (`docs/platform/work-state/spec.md` section 1a). Not revived: the plan, admission, lead and
  land doors now carry the safety; the fast lane is the smallest shape of those same doors (L10), not a second path.
- Admission in code (`wake.rs` `admit_ready`, `lead_load` in `supervisor.rs`, claim refs), the widen door
  (`portfolio.rs`, spec section 4.2), the land door's plan-contract gate and its closing of cited rows: reused as is;
  the fast lane adds one renderer, one ordering rule, one reserved slot and one widen limit.
- `parts.default` exists since `163f05baa4` and is required on every decision question; nothing applies it.
  The `questions.delivery-pending` type (spec section 5.1) is the precedent for adding a stream type at
  `schemaVersion` 1. The approval doors already accept only `answered`/`acked`
  (`declare.rs` `require_answered`, `plan-contract-check.mjs` `ANSWERED_STATES`), so a new `defaulted` state is refused
  there by construction.
- `tend_heads`, `pane_activity`, `tickets_activity` and `nudge_idle_heads` in `apps/fgos/src/wiring/supervision.rs`
  already read a head's pane and tickets on every full tick; the turn-end event is one more decision there. The raise
  without a definition file follows `user-manager-gone` (`core/watcher/README.md`).
- `fgos watcher tune --set sessionIdleLimit=<n>` is the door for the idle threshold; this plan changes the committed
  value in `.fgos/config.yaml` with its `@fgos:why`, because the tune door writes a value but no reason.
- `runner.confinement.seatTarget` is the precedent for a boolean seat switch under the protected `runner.confinement`.
- Row `p-yncm5wec4t` (`npm run build:skills` fails in a fresh linked worktree with `rule-owner-unknown`) is the
  first refusal of the regenerate chain; phase 4 closes it.

## Outcome

- A backlog row that is small by a mechanical rule is sent by the secretary (or the supervisor) with one verb,
  `fgos supervisor fast-lane <row>`. The verb renders a one-phase plan record (`lane: fast`) from the row and admits
  it in the same call when a lead slot is free, using one reserved fast-lane slot. The lead reads the row and the code,
  widens the footprint to the files it needs (at most 6, none on a guarded path), runs one unit, reviews once, lands
  with the named tests (the land gate is the fast lane's closing gate) and sets the plan `done`, which closes the row.
  No shaper, no planner, no hand-written plan.md, no separate admission round. A row that turns out not small is
  refused `fast-lane-not-small` at the widen door or the plan check, and the lead hands it to the full path.
- An open decision question that is not marked `boundary` is defaulted by the watcher at its deadline (its own, else
  `watcher.questionDefaultAfterMinutes` after it was asked, 120 by default). The asker goes on with its stated default,
  a parked phase whose lifter is that question is lifted, and a later owner answer is still taken. A defaulted question
  never counts as answered for an approval.
- With `runner.confinement.regenerateChain` on, a confined worker runs the exact `land.regenerate.run` command in its
  seat; with `runner.confinement.planFootprintWrites` on, its write scope is the plan's effective footprint, and every
  path it wrote outside its `--writes` is recorded as `selfWidened` in the run result. Both are off in the release
  standard and on in this project.
- A live lead that ends its turn with phases left and nothing running is raised as `lead-turn-ended` on the next full
  watcher tick (at most `watcher.activeIntervalSec`, 60 s, later), instead of after 75 minutes. The idle limit for other
  heads is 2 periods (30 minutes).

## Acceptance criteria

1. [core] A `lane: fast` plan shaped like the golden fixture `test/scripts/fixtures/fast-lane-plan/` passes
   `node scripts/plan-contract-check.mjs --plan <fixture>`, and each small rule broken alone fails it with an error
   starting `fast-lane:` naming the rule: two phases; more than 6 code paths (the plan directory and
   `land.regenerate.files` do not count); a glob code path; a path on a guarded glob of `plan-vocabulary.v1.json`
   (`fastLane.guarded`); a `declare:` row; a Beyond-the-rule row. A plan without `lane` is judged as before. Proof:
   `node --test test/scripts/plan-contract-check.test.mjs` (phase 1).
2. [core] `fgos supervisor fast-lane <row>` on an open row with a free slot writes `plans/<yymmdd-hhmm>-fast-<row>/`
   (plan.md byte-equal to the golden fixture modulo id, dates, base, host and lead; one phase file) with
   `status: running`, `lead`, `host`, `base` and `source: [<row>]` in one commit, takes the plan claim and starts the
   lead through the start port; with no free slot it writes the plan `ready` and starts nothing. Refused by name: a row
   that is not open, a row already in the `source` of a plan that is not `withdrawn`, a row whose `area` is not a
   component. Proof: `cargo test -p fgos-supervision --test fast_lane` plus one wiring case in
   `apps/fgos/tests/supervision_verbs.rs` (phase 2).
3. [core] Admission counts a running fast plan against `supervisor.fastLaneLeads` (standard 1) before
   `supervisor.maxLeads`, and orders a ready fast plan before every non-fast ready plan of the same priority: with
   `maxLeads` reached and the fast slot free a ready fast plan is admitted and a non-fast ready plan is held
   `held-max-leads`; with both full the fast plan is held `held-max-leads`. Proof:
   `cargo test -p fgos-supervision --test wake` (phase 2).
4. [core] `fgos supervisor widen` on a `lane: fast` plan refuses `fast-lane-not-small: <rule>` and records nothing when
   the widened code footprint would pass 6 paths or touch a guarded glob; a plan without `lane` widens as before. Proof:
   `cargo test -p fgos-supervision --test portfolio` (phase 2).
5. [core] `questions ask` accepts an optional `deadline` (RFC 3339 UTC, later than now) and an optional `boundary`
   (`grant` | `sandbox` | `protected-config` | `locked-law`); `deadline` together with `boundary`, or either on a question
   without options, is refused `question-unclear` naming the field. `apply_due_defaults(now, defaultAfter)` appends one
   `questions.defaulted` for each open decision question asked on this machine, with no `boundary`, whose deadline (its
   own, else `askedAt + defaultAfter`) has passed, and none for a `boundary`, discovery, answered or cancelled question
   or when `defaultAfter` is 0; a second call appends nothing. The fold takes an answer after `defaulted` (and after an
   ack of a default), an ack of `defaulted`, a cancel of `defaulted`. Proof: `cargo test -p fgos-questions` (phase 3).
6. [core] A defaulted question is not an approval: `authority declare --approved-by <defaulted id>` is refused
   `approval-not-answered`, and the plan check's Beyond the rule reads it as not answered. Proof:
   `cargo test -p fgos --test authority` (new case) and the existing `ANSWERED_STATES` cases of
   `test/scripts/plan-contract-check.test.mjs` (phases 1 and 3).
7. [core] `fgos questions list` and `show` print a defaulted question with state `defaulted`, the default taken, and
   `answer still accepted`; the receipt hook prints one line for a defaulted, unacked question of the session and blocks
   one Stop, as for an answered one. Proof: `cargo test -p fgos --test questions_verb --test questions_hook` (phase 3).
8. [core] A full watcher tick runs `apply_due_defaults` with `watcher.questionDefaultAfterMinutes` (standard 120;
   0 turns it off) and a second tick appends nothing; the keeper reads a defaulted question as a lifter of a parked
   phase, as it reads an answered one. Proof: new cases in `apps/fgos/tests/supervision_verbs.rs`;
   `cargo test -p fgos-config` for the key (phase 6).
9. [core] On a full tick, a live lead whose pane is idle, that holds no `running` ticket, and whose `running` plan has a
   phase not `done`, `withdrawn` or `parked`, raises one `lead-turn-ended` event (subject the lead role, a stable id for
   one idle period, action `watcher.actions.lead-turn-ended`, default wake-supervisor); a busy or unknown pane, a running
   ticket, an all-parked plan or a plan not `running` raise none. Proof: the pure decision in
   `cargo test -p fgos-supervision --test watcher`, one wiring case in `apps/fgos/tests/supervision_verbs.rs` (phase 5).
10. [core] `.fgos/config.yaml` sets `watcher.sessionIdleLimit: 2` with an `@fgos:why` naming the audit, and
    `node --test test/config/committed-config-render.test.mjs` passes (phase 5).
11. [core] With `runner.confinement.planFootprintWrites` true, a unit run with `--plan <dir> --phase <id> --writes A`
    may write a path B inside the plan's effective footprint and its run result lists `selfWidened: [B]`; a path outside
    the footprint is still refused; with the switch false (the standard) B is refused as today. Proof:
    `cargo test -p fgos-execution-engine --test unit_run --test confinement_policy` (phase 4).
12. [core] With `runner.confinement.regenerateChain` true, the seat policy lets the worker run exactly the configured
    `land.regenerate.run` command, and `npm run build:skills` succeeds in a fresh linked worktree of main (row
    `p-yncm5wec4t`); `reports/` holds the reproduction of every refusal of the chain before and after. Proof: the named
    engine and agent-context-engine tests of phase 4 and its report (phase 4).
13. [core][live-proof: supervisor] On the activated release, one real unit with both switches on runs
    `land.regenerate.run` in its seat with no refusal and its tree is clean afterwards.
14. [core] `core/skills/fgos-lead/SKILL.md` carries a Fast lane section (accept, widen, one unit, one review and at most
    one fix unit, `fgos land --test` as the closing gate, `done`, escalation by `withdrawn` plus one
    `coordination-help` event `fast-lane-escalated`), the rule for a defaulted question and the review of `selfWidened`;
    `fgos-secretary` sends a small request to `fgos supervisor fast-lane`; `fgos-supervisor` handles
    `fast-lane-escalated`, `lead-turn-ended` and `question-defaulted`. `npm run build:skills` leaves `git status` clean
    (phase 7).
15. [core][live-proof: supervisor] A real one-hunk backlog row sent by the secretary through
    `fgos supervisor fast-lane` reaches main in at most 45 minutes from the verb call to its land, with at most 2 agent
    sessions started for it (the lead and one worker), at most 3 commits on main and no supervisor wake; measured from
    `git log` and `fgos metrics query --kind fgos.supervisor.wake`. If the land fixes of the sibling plans are not yet
    activated, the closing report records the measured time and this target stays the named follow-up.
16. [debt-ok] 24 hours after activation, wakes per trigger (query in `core/watcher/README.md`) show
    `lead-turn-ended` and `session-idle` at the new limits, with false wakes counted.
17. [core] `fgos release check --worktree <integration worktree>` shows no new red against the branch point (phase 8).

## Non-goals

- Anything multi-phase plans do differently: their planner, admission order, closing gate and release check stay.
- The first half of 3A (the runner wakes the head when its ticket settles), the `request result` polling paragraph of
  `fgos-lead`, `land.rs`, the run supervisor and tickets: sibling plan `261213-0816-land-and-run-fail-early-visible`.
- Raising `supervisor.maxLeads`, removing ordering holds, moving progress commits to the event store (audit fix 5).
- A diff-size cap at the land door (it would touch `land.rs`); the file cap and guarded paths stand in for it.
- Any default for a `boundary` question; any change to who may answer.
- Any write outside the plan's declared footprint and any command other than `land.regenerate.run` in a seat.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fast-lane rules as data: `lanes`, `fastLane.maxPhases`, `fastLane.maxFiles`, `fastLane.guarded` | `supervision/plan-vocabulary.v1` | extends the one vocabulary file the Rust portfolio reader and the plan check already share; no new contract |
| plan check of a `lane: fast` plan | `supervision` | survivor: scripts/plan-contract-check.mjs; retired: none |
| closing gate of a fast plan is its land gate | `supervision` | edits the rule unit core/instructions/ready-plan-runs-unattended.md and plan-contract.md section 2-3 |
| `fgos supervisor fast-lane <row>`: render a one-phase plan from a row and admit it | `supervision` | at: packages/supervision/rust/src/fast_lane.rs; uses: packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/portfolio.rs |
| verb row and help of `supervisor fast-lane` | `verb-manifest-projection` | src/cli/command-registry.mjs; the manifest is regenerated |
| grant of `supervisor fast-lane` to the supervisor (the secretary inherits) | `session-host/head-permissions.v1` | one `allow` row |
| reserved slot `supervisor.fastLaneLeads`, admission order of fast plans | `supervision`, `config` | survivor: lead_load in supervisor.rs; retired: none |
| widen limit `fast-lane-not-small` | `supervision` | survivor: the widen door (portfolio.rs); retired: none |
| question fields `deadline`, `boundary`; `questions.defaulted` | `questions/questions-input.v1`, `questions/question-event-payloads.v1`, `questions/question-event-streams.v1` | added at schemaVersion 1, as `delivery-pending` was |
| `apply_due_defaults`, fold of `defaulted` | `questions` | survivor: store.rs fold and usecase.rs; retired: none |
| watcher step applying due defaults, key `watcher.questionDefaultAfterMinutes` | `supervision`, `config` | in the tick wiring next to tend_heads |
| `lead-turn-ended` raise | `supervision` | survivor: tend_heads and watcher.rs; retired: none |
| worker write scope is the plan footprint, `selfWidened` record | `execution-core`, `run-a-unit`, `footprint-write-scope-overlap-rule` | the run door already reads the effective footprint for `--writes` |
| seat runs `land.regenerate.run`; switches `runner.confinement.regenerateChain`, `planFootprintWrites` | `agent-confinement`, `config` | survivor: the seat policy and runner.confinement.seatTarget precedent |
| regenerate chain works in a linked worktree | `agent-context-engine` | row p-yncm5wec4t |
| lead, secretary, supervisor skill text | `supervision` | sources core/skills/*; copies regenerated |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Fast-lane rules as data and the plan check](phase-01-fast-lane-rules.md) | - | packages/supervision/contracts/plan-vocabulary.v1.json, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, test/scripts/fixtures/fast-lane-plan/**, core/skills/_shared/plan-contract.md, core/instructions/ready-plan-runs-unattended.md | 1 | done |
| 3 | [Question deadline, boundary and the defaulted record](phase-03-question-defaults.md) | - | packages/questions/contracts/**, packages/questions/rust/**, core/questions/definitions/question-defaulted.query.json, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/questions_hook.rs, apps/fgos/src/wiring/head_questions.rs, apps/fgos/src/wiring/authority.rs, apps/fgos/tests/questions_verb.rs, apps/fgos/tests/questions_hook.rs, apps/fgos/tests/questions_head.rs, apps/fgos/tests/authority.rs, docs/platform/questions/spec.md, core/skills/_shared/owner-communication.md | 1 | done |
| 4 | [Confined worker regenerate chain and plan-footprint writes](phase-04-worker-regenerate-and-footprint.md) | - | packages/execution/engine/src/unit_run/**, packages/execution/engine/src/confinement/policy/**, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/tests/confinement_policy.rs, apps/fgos/src/wiring/run.rs, apps/fgos/src/wiring/unit_run_host/**, packages/agent-context-engine/rust/src/**, packages/agent-context-engine/rust/tests/**, core/config-schema/runner.schema.yaml, core/config-standard/runner.yaml, docs/platform/agent-confinement/spec.md, domains/coding/AGENTS.md, domains/coding/task-specs/implement-item.md, `packages/config/contracts/fixtures/repo-differences.v1.json`, `apps/fgos/src/wiring/authority_model_dir.rs` | 1 | done |
| 5 | [A lead that stops with phases left is raised at once](phase-05-lead-turn-ended.md) | - | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/watcher/README.md, docs/platform/supervision/spec.md, .fgos/config.yaml | 1 | done |
| 2 | [The fast-lane door, its slot and its widen limit](phase-02-fast-lane-door.md) | 1, 5 | packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/Cargo.toml, packages/supervision/rust/tests/fast_lane.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/portfolio.rs, src/cli/command-registry.mjs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md | 2 | done |
| 6 | [The watcher applies due question defaults](phase-06-watcher-applies-defaults.md) | 2, 3 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/watcher.yaml, core/config-schema/watcher.schema.yaml, docs/platform/supervision/spec.md | 3 | done |
| 7 | [Skills, switches and changelog](phase-07-skills-and-switches.md) | 1, 2, 3, 4, 5 | core/skills/fgos-lead/SKILL.md, core/skills/fgos-secretary/SKILL.md, core/skills/fgos-supervisor/SKILL.md, .fgos/config.yaml, changelog.d/261213-0816-fast-lane-and-unblocking.md | 3 | done |
| 8 | [Integration and closing gate](phase-08-integration.md) | 1, 2, 3, 4, 5, 6, 7 | plans/261213-0816-fast-lane-and-unblocking/reports/** | 4 | done |

Phase 5 holds no owner decision (the owner set the idle limit and the turn-end event directly) and is `ready`; every
other phase waits on the question named in Owner questions and starts when it is answered. The serial waves carry
the hot files: `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs` and
`docs/platform/supervision/spec.md` are written by phase 5 (wave 1), then phase 2 (wave 2), then phase 6 (wave 3);
`.fgos/config.yaml` by phase 5, then phase 7. Files under `land.regenerate.files` are in the plan footprint only and
are rebuilt at land. `fgos resource-check --plan` (2026-12-13): accept, 0 findings, waves 1: 1, 3, 4, 5; 2: 2;
3: 6, 7; 4: 8; its four collisions are exactly the serialized hot files above. `fgos resource-check --portfolio`:
accept, no collision (sibling overlaps are named in Risks). `node scripts/plan-contract-check.mjs --plan`: ok.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land each phase branch with the tests its phase file names | fgos land <branch> --test <path> | lead |
| closing gate on the plan's own change | fgos release check --worktree <integration worktree> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| 1A: new verb grant `supervisor fast-lane`, reserved fast-lane lead slot, land gate as the closing gate of a fast plan (phases 1, 2, 7) | q-3lkrlgheaa (reports/question-1.json) |
| 3A: question defaults apply at their deadline, except `boundary` questions (phases 3, 6) | q-kz3r3azmcc (reports/question-2.json) |
| 4A: seat runs `land.regenerate.run`; worker writes inside the plan footprint; two protected `runner.confinement` switches (phases 4, 7) | q-t4msjydzwk (reports/question-3.json) |

### Split
Parallel by layer and file: four independent wave-1 phases (rules, questions, worker seat, turn-end), then the
fast-lane door and the defaults wiring serialized on the one hot wiring file, skills last; one step per mechanism with
no staged compatibility shims, because each mechanism is behind its own switch or its own `lane` value and reverts by
one commit.

## Owner questions


Answered by the owner on 2026-12-13: q-3lkrlgheaa A (fast lane through the lead door), q-kz3r3azmcc A (default applies at the deadline), q-t4msjydzwk A (regenerate chain and plan-footprint writes).
Asked on 2026-12-13 from these files: q-3lkrlgheaa (1A), q-kz3r3azmcc (3A, defaults half), q-t4msjydzwk (4A). The owner chose A for all three in chat on 2026-12-13.

- q-3lkrlgheaa (`reports/question-1.json`) — Fast lane: may the lead take a small backlog row as a one-phase plan, with its own grant,
  slot and gate? (recommended: the owner's 1A)
- q-kz3r3azmcc (`reports/question-2.json`) — Owner questions: apply the stated default at the deadline, except trust-boundary
  questions? (recommended: the owner's 3A)
- q-t4msjydzwk (`reports/question-3.json`) — Confined workers: may they run the land regenerate chain and write inside the plan
  footprint? (recommended: the owner's 4A)

## Risks and rollback

- **Sibling overlaps (named, met at land; overlap is advice).**
  - `261213-0816-land-and-run-fail-early-visible` rewrites only the `request result` polling paragraph of
    `core/skills/fgos-lead/SKILL.md` (Per wave, step 3); phase 7 adds a Fast lane section, one Land refusals row and
    two rules elsewhere and never edits that step. The same sibling owns the run supervisor, tickets and the
    ticket-settle wake: if it changes `apps/fgos/src/wiring/supervision.rs` (wake on settle) or the unit-run engine
    (`packages/execution/engine/src/unit_run/**`, run heartbeat and stderr in the ticket), phases 2, 5, 6 and 4 merge
    the trunk before land. Phase 5's `lead-turn-ended` requires no running ticket, so it stays quiet while a lead
    legitimately waits for a ticket wake once that sibling removes the never-end-your-turn rule.
    Measured footprint overlap with its draft (2026-12-13): `apps/fgos/src/wiring/supervision.rs` (its land-attempt
    record and `mod tests`), `apps/fgos/src/wiring/unit_run_host/host.rs`, `packages/execution/engine/src/unit_run/run.rs`
    and `packages/execution/engine/tests/unit_run.rs` (its commit-only resume), `core/skills/fgos-lead/SKILL.md`,
    `docs/platform/supervision/spec.md`, `.fgos/config.yaml`. Different functions and sections; whichever lands second
    merges the trunk (never rebases).
  - `261213-0816-narrow-test-evidence` owns `packages/*/rust/tests/**`, `apps/fgos/tests/**` and the crates'
    `Cargo.toml` (it merges each crate's integration tests into one binary where cheap), `core/skills/_shared/plan-contract.md`
    and `domains/coding/task-specs/implement-item.md` (verify text). If it lands first, a test file this plan names
    (`--test fast_lane`, `--test wake`, `--test watcher`, `--test unit_run`, `--test questions_verb`, ...) may live
    under a merged binary: each phase extends the test where the behaviour's owning proof then lives and runs it with
    that binary's name; phase 1 edits only the `lane` key of plan-contract.md section 2 and one paragraph of section 3;
    phase 4 edits only the generated-files paragraph of the task spec.
  - Older active plans (plan check warnings, advice): `261205-2218-work-pull-one-order-for-preparation-and-admission`
    (`ready`, blocked by the running `261125-2137-domain-agnostic-item-component`) replaces admission order with one
    pull order in `packages/supervision/rust/**`. If it lands before phase 2, the rule "a ready fast plan goes before
    non-fast plans of the same priority" and the fast-lane reserve go into its one order and capacity read, not into
    `wake.rs` `order`; if phase 2 lands first, that plan carries the rule over (L10, one order). The running
    `261125-2137-domain-agnostic-item-component` also writes `portfolio.rs`, `wake.rs`, the head permission table and
    the command registry; phase 2 merges the trunk before its land.
  - `261213-0816-stop-self-congestion` has no file overlap measured; it may change `.fgos/config.yaml` lines
    (`eventStore.intervalSec`) other than the ones phases 5 and 7 edit.
- **A large change enters the fast lane.** The 6-file cap, the guarded globs, the single review and the land gate
  bound it; the widen door and the plan check refuse by name, and escalation keeps the worktree for the full path.
- **The fast lane skips `fgos release check`.** Trunk-wide certification stays at release (unchanged); the land gate
  still runs the named tests and the changed crates' `cargo test`.
- **Older release on another machine.** New fields on `questions.asked` are skipped by an older release (the payload
  denies unknown fields, spec section 5.1), so such a question is invisible there until both machines run the release
  carrying phase 3; the release rolls out to every machine of the project together.
- **A trust question not marked `boundary` defaults.** The approval doors refuse a default (criterion 6), so no grant,
  component or Beyond-the-rule item passes on a default; owner-communication.md tells askers to mark it.
- **A worker writes another phase's file.** `selfWidened` names it in the result the lead reviews; the land merges or
  refuses it as a conflict.
- **Rollback.** Each phase is one squash land; revert that commit. The switches revert without code: `lane` absent,
  `watcher.questionDefaultAfterMinutes: 0`, `runner.confinement.regenerateChain: false`,
  `runner.confinement.planFootprintWrites: false`, `supervisor.fastLaneLeads: 0`, `watcher.sessionIdleLimit` back to 5.
  A `questions.defaulted` record already written stays in the log (L1); a later owner answer supersedes it.
