---
contract: plan-v1
title: "Orchestration reacts faster: stop false wakes, lost causes and stuck admissions"
status: ready
base: 466741509ac81b8a6755d415369230906cdc61e5
priority: P1
blockedBy: []
footprint:
  - plans/261220-1401-orchestration-reacts-faster/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - packages/supervision/rust/src/keeper.rs
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/tests/keeper.rs
  - packages/supervision/rust/tests/sources.rs
  - packages/supervision/contracts/scheduling-record.v1.json
  - packages/workflow/rust/src/records.rs
  - packages/workflow/rust/tests/projection.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/tests/backlog_door.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - domains/coding/rust/src/plan/rules.rs
  - domains/coding/rust/tests/plan_check.rs
  - core/skills/_shared/plan-contract.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - core/watcher/definitions/session-no-result.query.json
  - core/watcher/definitions/supervisor-wake-failed.query.json
  - packages/supervision/rust/tests/definitions.rs
  - apps/fgos/src/wiring/head_session/start.rs
  - core/config-standard/runner.yaml
  - .fgos/config.yaml
  - docs/platform/supervision/spec.md
  - changelog.d/**
source:
  - p-6e3y2pc47z
  - p-7km3tedgez
  - p-4zk57qmynl
  - p-pyzphtk4ru
  - p-cl3rqf4sdb
  - p-22ej6x7loc
  - p-5qreqhts4k
  - p-kd6dthfwkq
  - p-mxd3twqmkt
  - p-yvrredtequ
  - p-5lzbe67n7y
  - p-7hr52jdvbi
  - p-ksba6jri66
  - p-hiuuaescu3
  - p-f3vvnxyd43
  - p-u7t6ws4ezy
  - p-r3qqgwtcai
keepOpen:
  - p-5qreqhts4k
  - p-hiuuaescu3
  - p-cl3rqf4sdb
  - p-7km3tedgez
  - p-mxd3twqmkt
  - p-5lzbe67n7y
created: 2026-12-20
---

# Orchestration reacts faster

Bound row: `p-6e3y2pc47z` (2026-12-20): one plan over twelve open rows about the supervisor, the keeper, the watcher,
the wake and the periodic review. Each is a bounded fix; together they stop wakes, starts and admissions being spent
on a false event or failing with the cause dropped. The rows the parent left out (p-jeiiqpugwc, p-whvn2fgyep,
p-sdwybf7yre, p-2wb2lfgky3, p-lkzx3oygy4) stay out.

Facts checked on main at `466741509a` before writing (each phase file repeats the ones it needs):

- **p-7km3tedgez.** `HostStart::start` (`apps/fgos/src/wiring/supervision.rs`) turns a failed `session start` child
  into `refusal_code_of(&out, "session-start")`, which keeps the code alone: the JSON `message`/`why` on stdout and
  the detail after `fgos: <code>: ` on stderr are dropped. `WakeInProcess::wake` folds `StartFailed`, `Backoff` and
  three other outcomes into `watcher::WakeOutcome::Refused`, and the watcher still counts the tick under
  `woke-supervisor`. The `supervisor-wake-failed` definition's row reason names no cause.
- **p-4zk57qmynl.** `admit_on_record` (`packages/supervision/rust/src/wake.rs`) takes the claim `plan:<dir>`; a claim
  left by the planning lane answers `held-claimed:<role>` and admission refuses with
  `admission-claim-refused:held-claimed:<role>`. Nothing releases a planner's claim when the plan goes `ready`.
- **p-pyzphtk4ru, p-cl3rqf4sdb.** In `watcher.rs`, a duplicate `review-due` row re-runs `start-review` every tick
  once the previous attempt is no longer in flight; a review that settled failed in 20 s is therefore retried on the
  next tick (about once a minute on 2026-12-11). The seat default `claude-cli-bwrap`
  (`core/config-standard/runner.yaml`) passes `--allowedTools "Bash(cargo:*),Bash(node:*),Bash(npm test:*)"`, so a
  review on the claude seat is refused every `fgos` read verb. `.fgos/config.yaml` holds
  `watcher.actions.review-due: none`.
- **p-22ej6x7loc, p-5qreqhts4k.** `keeper::decide` (`packages/supervision/rust/src/keeper.rs`) raises
  `needs-judgement` `needs-missing` for every record with no `needs`. Two sources make such records on purpose: the
  plans source for an all-parked running plan (`sources.rs`), and the seam (`packages/workflow/rust/src/records.rs`
  `records_of_item`) for a hop whose workflow runs as a case (`coding/discover`, `coding/retro`, `coding/cleanup`
  have `runner: { kind: case }`), which the comment says no door opens for an item.
- **p-kd6dthfwkq.** `core/watcher/definitions/session-no-result.query.json` counts every `fgos.run.settled` per
  subject, whatever its `fgos.run.verdict`, against `watcher.sessionNoResultLimit` (default 0).
- **p-mxd3twqmkt.** `watcher.rs` has 24 `errors +=` sites and 10 `problems.push` sites; the rest count an error with
  no problem text.
- **p-yvrredtequ.** `HostHeadPorts::handoff` (`apps/fgos/src/wiring/head_session/start.rs`) returns the latest
  handoff of the lineage whenever one exists, and `head_start_request` then sets `agentLifecycle: rotate`, so every
  later start of that head carries a handoff a successor already consumed. `rotation::handoff` already answers
  whether a successor still awaits its answer (`answered.json`).
- **p-5lzbe67n7y.** `run_keeper` (`wake.rs`) propagates the error of `players.wake` with `?`, so one mail refused
  `sender-share-full` fails the whole keeper pass and `wake()` raises `keeper-failed:<code>` as `needs-judgement`.
- **p-7hr52jdvbi.** The keeper and the fast lane judge "a plan holds this row" by the plan's `source:` alone
  (`standing_order_source.rs` `named_by_plan`, `fast_lane.rs`). A plan can hold a row only by footprint
  (`plans/backlog/<id>-*.md`) or criteria, and nothing refuses that.
- **Check-only rows.** p-ksba6jri66: no `plan-no-progress` definition exists any more under
  `core/watcher/definitions/`; the pace definition `core/watcher/pace/watcher-active.query.json` remains.
  p-f3vvnxyd43: documented by `b68db60b60` in `docs/platform/packaging-distribution/spec.md`. p-u7t6ws4ezy: the
  identity lookup is in process now (0.14 to 0.44 s measured per the bound row). p-r3qqgwtcai: superseded by the
  trunk-transaction-only land. p-hiuuaescu3: needs one live review on the current release.

## Outcome

A failed supervisor start names its cause in the wake record and the queue row; a keeper mail refused for a full
share is a recorded hold, not a failed pass; every watcher error names its problem; a failed periodic review waits
for its cadence and, on the claude seat, can read the `fgos` verbs its brief uses, so `review-due` is back on; a
parked plan or a case-run hop is a named hold, never a false `needs-judgement`; a planner's claim no longer blocks
admission of the plan it handed to `ready`; a plan holds a row only through `source:`; `session-no-result` fires
only for runs that settled with no result; and a head start carries a rotation handoff only while a successor
awaits it.

## Acceptance criteria

1. [core] A `session start` child that fails with a JSON or stderr message gives `HostStart::start` an error of
   the form `<code>: <message>` (bounded), the `fgos.supervisor.wake` span's `error` carries it, and `supervisor
   wake --json` shows it; owning test beside `refusal_code_of` in `apps/fgos/src/wiring/supervision.rs`
   (p-7km3tedgez).
2. [core] A keeper wake whose mail is refused `sender-share-full` records a `hold` decision with reason
   `mail-full:<recipient>` and the keeper pass goes on to the other records; no `keeper-failed` event is raised for
   it. Owning test in `packages/supervision/rust/tests/wake.rs` (p-5lzbe67n7y).
3. [core] Every watcher tick that counts an error also pushes a problem naming its source and code; a tick whose
   wake answered refused is labelled apart from `woke-supervisor`. Owning tests in
   `packages/supervision/rust/tests/watcher.rs` (p-mxd3twqmkt, p-7km3tedgez).
4. [core] A periodic review that settled failed is not started again for the same `review-due` episode until the
   review cadence has passed; owning test in `packages/supervision/rust/tests/watcher.rs` (p-pyzphtk4ru).
5. [core] A running plan whose remaining phases are all parked yields a keeper `hold` with reason `all-parked`, and a
   seam hop whose workflow runs as a case yields a `hold` naming the case runner; neither raises `needs-judgement`.
   An unnamed running lead with an unparked phase still raises `needs-missing`. Owning tests in
   `packages/supervision/rust/tests/keeper.rs` and `packages/workflow/rust/tests/projection.rs` (p-22ej6x7loc,
   p-5qreqhts4k).
6. [debt-ok] The keeper starts discovery for a coding item whose ceiling reaches plan (p-5qreqhts4k, second half):
   who opens a case-run hop is a design choice left as named debt.
7. [core] When the holder of a plan's claim sets that plan `ready` through the work-item door, the claim is released
   in the same write (reason `handed-to-ready`); a `ready` set by any other writer leaves the claim untouched. Owning
   test in `apps/fgos/tests/backlog_door.rs` (p-4zk57qmynl).
8. [core] `fgos coding plan check` fails a `draft`, `ready` or `running` plan whose footprint names a backlog row file
   (`plans/backlog/<id>-*`) whose id is not in `source:`; the plan contract says a plan holds a row only through
   `source:`. Owning test in `domains/coding/rust/tests/plan_check.rs` (p-7hr52jdvbi).
9. [core] `session-no-result` raises no row for runs that settled with verdict pass or findings, and still raises one
   for runs that settled with no result; `supervisor-wake-failed` names the error in its row reason; no shipped
   definition raises a stall row for a plan whose newest status is `done`. Owning tests in
   `packages/supervision/rust/tests/definitions.rs` (p-kd6dthfwkq, p-ksba6jri66, p-7km3tedgez).
10. [core] A head start whose lineage's latest handoff was already answered starts with `agentLifecycle: start` and no
    handoff; a start whose successor still awaits its answer carries it. Owning test in
    `apps/fgos/src/wiring/head_session/start.rs` (p-yvrredtequ).
11. [debt-ok] Per the owner's answer to q-47nia23qni (phase 08): the claude seat's confined invocation allows the
    `fgos` read verbs the review brief runs, and committed `.fgos/config.yaml` sets `watcher.actions.review-due:
    start-review` (p-cl3rqf4sdb, p-pyzphtk4ru). Phase 08 lands on its own and never holds the plan: if it is not
    done when phase 09 closes (no answer yet, or answer C), the closing report names both rows as debt and they go
    in `keepOpen`.
12. [core][live-proof: supervisor] On an activated release carrying this plan, one watcher-started periodic review
    reaches a model and settles with a pass or findings claim, on the claude seat or another; recorded with its unit
    run id in `reports/live-proof.md` (p-hiuuaescu3, p-cl3rqf4sdb).
13. [core][live-proof: supervisor] One day of watcher ticks on that release: every error row names its problem, the
    cause of the start refusals of p-7km3tedgez is read from the wake records and fixed or opened as its own row,
    and no `keeper-failed` `sender-share-full` event appears; recorded in `reports/live-proof.md` (p-7km3tedgez,
    p-mxd3twqmkt, p-5lzbe67n7y).
14. [core] `reports/checks.md` records the check-only rows with their evidence: p-f3vvnxyd43 (the spec section of
    `b68db60b60`), p-u7t6ws4ezy (a measured `fgos identity resolve` time on this machine), p-r3qqgwtcai (superseded by
    the trunk-transaction-only land, with the commit) and p-ksba6jri66 (the criterion 9 test).

## Non-goals

- p-jeiiqpugwc (mixed pane output, cause not found), p-whvn2fgyep (per-message delivery record needs a design),
  p-sdwybf7yre and p-2wb2lfgky3 (open design choices), p-lkzx3oygy4 (a quality guard).
- Finding the cause of the start refusals of p-7km3tedgez in this plan's code: the fix carries the cause into the
  records; the cause is read from them on the live window (criterion 13).
- Who opens a case-run hop for an item (criterion 6): named debt, kept open on p-5qreqhts4k.
- Raising `watcher.sessionNoResultLimit` or any other threshold; changing the mailbox per-sender share.
- Matching a held row by plan criteria text: `source:` stays the one place a plan names the rows it holds.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Start refusal keeps the host's message beside its code | supervision | extends `refusal_code_of`; survivor: the code-only form as the prefix |
| A keeper mail refused for a full share becomes a recorded hold | supervision | inside `run_keeper`; no new event kind |
| Every watcher error names its problem; refused wake labelled apart | supervision | extends `TickReport.problems`; no new metric |
| A failed review waits for its cadence before a retry | supervision | inside `run_action`'s `StartReview`; reuses `State.review_started` |
| A keeper record names why it has no need (`hold`) | supervision | survivor: `scheduling-record.v1` gains an optional field; `needs-missing` stays for records with neither |
| Seam record of a case-run hop carries its hold | workflow | inside `records_of_item`; no door opens a case |
| `ready` by the claim holder releases the claim | work-item/backlog-door.v1 | reuses the existing release event; no new verb |
| Plan check: a footprint row must be in `source:` | coding-pack | one more rule in `plan/rules.rs`; plan contract text updated, renders regenerated |
| `session-no-result` filters by verdict; wake-failed reason names the error | supervision | definition data only; reuses the query `where` clause |
| Head start carries a handoff only while awaited | session-host | reuses `rotation::handoff` answered check; survivor: `HostHeadPorts::handoff` |
| Claude seat read verbs; `review-due` back on | config | default and committed config only, per the owner's answer |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [Wake and keeper failures keep their cause](phase-01-wake-and-keeper-keep-cause.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, changelog.d/261220-1401-wake-failures-keep-their-cause.md | ready |
| 02 | [The watcher names every error and paces a failed review](phase-02-watcher-errors-and-review-pace.md) | - | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, changelog.d/261220-1401-watcher-errors-named.md | ready |
| 03 | [A record with no need says why](phase-03-keeper-no-need-reason.md) | - | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/contracts/scheduling-record.v1.json, packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/projection.rs, changelog.d/261220-1401-keeper-holds-not-judgements.md | ready |
| 04 | [A planner's claim ends when the plan goes ready](phase-04-claim-released-at-ready.md) | - | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs, packages/work-item/contracts/backlog-door.v1.json, changelog.d/261220-1401-ready-releases-claim.md | done |
| 05 | [A plan holds a row only through source](phase-05-plan-holds-rows-by-source.md) | - | domains/coding/rust/src/plan/rules.rs, domains/coding/rust/tests/plan_check.rs, core/skills/_shared/plan-contract.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/261220-1401-plan-rows-by-source.md | done |
| 06 | [Watcher definitions raise no false rows](phase-06-definitions-no-false-rows.md) | - | core/watcher/definitions/session-no-result.query.json, core/watcher/definitions/supervisor-wake-failed.query.json, packages/supervision/rust/tests/definitions.rs, changelog.d/261220-1401-session-no-result-real.md | done |
| 07 | [A consumed handoff is not handed out again](phase-07-handoff-only-while-awaited.md) | - | apps/fgos/src/wiring/head_session/start.rs, changelog.d/261220-1401-consumed-handoff.md | done |
| 08 | [The review reads on the claude seat and review-due is back](phase-08-review-seat-and-review-due.md) | 02 | core/config-standard/runner.yaml, .fgos/config.yaml, changelog.d/261220-1401-review-seat-read-verbs.md | ready |
| 09 | [Integration: combined gate, checks and live proofs](phase-09-integration.md) | 01, 02, 03, 04, 05, 06, 07 | plans/261220-1401-orchestration-reacts-faster/reports/**, docs/platform/supervision/spec.md | draft |

Phases 01 to 07 have disjoint footprints and run in parallel in wave 1. Phase 09 runs the closing gate on the plan
branch over phases 01 to 07, records the checks, lands, and later records the live proofs. Phase 08 is outside that
path: it waits for phase 02 (review-due goes back on only once a failed review stops retrying every tick) and for
the owner's answer to q-47nia23qni. Answered before phase 09's gate, it merges into the plan branch and lands with
it; answered later, it runs on its own branch from main and lands alone; answered C, it is withdrawn.
Implementation phases dispatch capability `code:implement`; phase 09 uses `code:test`.

Overlaps with other draft plans (advice, met at land): `apps/fgos/src/wiring/supervision.rs` and
`apps/fgos/tests/**` with 261220-0011 (head grants); `apps/fgos/tests/supervision_verbs.rs` with 261219-2355
(wake measurement); `.agents/skills/**` renders with both. The edits touch different functions.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| affected tests per phase | fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5 | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --branch orchestration-reacts-faster/plan | lead |
| land phase 08 alone, when answered after the plan land | fgos land --branch orchestration-reacts-faster/p08 | lead |
| release carrying the plan, for the live proofs | fgos release run | supervisor |
| count wake outcomes over the live window (criterion 13) | fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.outcome --by fgos.supervisor.error --agg count --since <start> --until <end> | supervisor |
| count watcher errors and problems (criterion 13) | fgos metrics query --kind fgos.watcher.tick --by fgos.watcher.outcome --by fgos.watcher.problem --agg count --since <start> --until <end> | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Phase 08: widened grant (claude seat read verbs) and a protected config key (`watcher.actions.review-due`) | q-47nia23qni |

### Split

Parallel by file boundary: seven implementation phases in one wave, one integration phase, one land; phase 08
(config only, waiting on the owner) joins that land if answered in time, else lands alone. No staged release: each change is small and reverted by reverting the one land commit. Live proofs are
named follow-ups recorded at close, never a hold on `done`.

## Owner questions

- q-47nia23qni: Let confined claude workers run 4 read-only fgos verbs, and turn the hourly review back on?
  (phase 08, grant; no default: phase 08 stays parked and the rest of the plan runs and lands without it)

## Outstanding questions

- q-47nia23qni: Let confined claude workers run 4 read-only fgos verbs, and turn the hourly review back on?

## Risks and rollback

- Phase 01 widens the error string: a consumer that matched the bare code must still match. Proof point for
  validating: every reader of `WakeSpan.error` and `StartFailed` matches by prefix or is moved in the same phase.
- Phase 02 delays a review retry: a real transient failure waits one cadence. That is the intended pace; the
  unbindable guard still raises one event per cause.
- Phase 03 turns two judgement cases into holds: a real defect hidden as a hold. Proof point: the unnamed-lead test
  still raises `needs-missing`, and a hold names its reason so `fgos supervisor plans` shows it.
- Phase 04 releases a claim on `ready`: a running plan reset to `ready` by its lead loses the lead's claim, which is
  correct (admission takes a fresh claim). Proof point: the test with another writer leaves the claim held.
- Phase 05 fails plans that hold rows by footprint only: any such open plan on main must be fixed in the same phase
  (run `fgos coding plan check --all` before and after).
- Phase 07: a successor that has not answered still gets its handoff; the answered check is the existing one used
  by the stop hook.
- Phase 08 widens what a confined claude worker may run to read-only `fgos` verbs; it waits for the owner.
- Rollback: the plan lands as one merge of its plan branch; revert that commit, and set `review-due` back to `none`
  with `fgos watcher tune` if the review misbehaves live. No phase changes state outside the repository before it
  lands.
