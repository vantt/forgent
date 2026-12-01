---
contract: plan-v1
title: "Confined heads never need the owner because of a lock or a read-only state path"
status: done
priority: P1
blockedBy: []
footprint:
  - packages/holder-lock/rust/src/scope.rs
  - packages/holder-lock/rust/src/lib.rs
  - packages/holder-lock/rust/tests/scope_rank.rs
  - packages/holder-lock/contracts/holder-lock.port.v1.json
  - apps/fgos/src/wiring/gateway_control.rs
  - apps/fgos/src/wiring/dispatch_subs/recover.rs
  - packages/config/rust/src/locks.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/src/driver.rs
  - packages/mailbox/rust/store/src/record/mod.rs
  - packages/execution/engine/src/accounts/state.rs
  - src/runner/merge.mjs
  - test/runner/merge.test.mjs
  - test/git/land-recovery.test.mjs
  - docs/platform/holder-lock/spec.md
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/**
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/tests/questions_head.rs
  - docs/platform/questions/spec.md
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/session_write_publish.rs
  - scripts/fgos-shell-integration.sh
  - test/scripts/fgos-shell-integration.test.mjs
  - src/session-host/head-grants.mjs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - docs/platform/run-supervisor/spec.md
  - src/runner/dispatch/confinement/**
  - packages/mailbox/rust/store/src/hook/**
  - packages/session-host/contracts/head-permissions.v1.json
  - docs/platform/agent-confinement/spec.md
  - core/skills/fgos-supervisor/**
  - core/skills/fgos-lead/**
  - core/skills/fgos-secretary/**
  - core/skills/fgos-shaping/**
  - changelog.d/261129-0800-confined-heads-locks.md
  - plans/261129-0800-confined-heads-locks/**
  - apps/fgos/tests/questions_hook.rs
  - apps/fgos/src/routing.rs
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/supervision.rs
  - .agents/skills/fgos-supervisor/**
  - .agents/skills/fgos-lead/**
  - .agents/skills/fgos-secretary/**
  - .agents/skills/fgos-shaping/**
  - plugins/fgOS/skills/fgos-supervisor/**
  - plugins/fgOS/skills/fgos-lead/**
  - plugins/fgOS/skills/fgos-secretary/**
  - plugins/fgOS/skills/fgos-shaping/**
base: 80c8e5026739da810e158773f4b51f16a843496c
source:
  - plans/discussions/ds-7zo4bszuq7-confined-heads-locks/DISCUSSION.md
  - p-btxvtb34u3
  - p-mqflawmhp6
  - p-5a6z5fuoq2
  - p-dbh2oykqk5
created: 2026-11-29
lead: head:lead-forgent-261129-0800-confin-c6b5f
host: fg-server2-jdp2bv
---

# Confined heads never need the owner because of a lock or a read-only state path

Mode: standard. Written from the settled discussion `ds-7zo4bszuq7` (D1-D4, design §6, tasks §7). No decision
below reopens D1-D4; each phase cites the decision it serves.

## Outcome

A confined head never needs the owner because of a lock or a read-only state path (D1). Every lock or state-write
problem a head meets ends in one of three ways without the owner:

- **busy**: the request's ticket waits for the lock up to one ceiling and then goes on (D3);
- **broken**: the head gets a refusal that names the real cause, and it raises coordination-help (D3);
- **never happens**: inside the cage a read verb writes nothing and a write verb goes through the request socket (D2).

The planner's choices inside the approved goal (decided, not asked, per product priority 2):

- **The ceiling is 15 minutes**, one constant `BUSY_CEILING_MS` in the holder-lock crate, the lowest layer that
  needs it (design principle 2). Why 15: the existing waits (merge.mjs 60 s, session write publish ~45 s) are
  shorter than a land holding the merge slot through its gates (E10), and the release step bound is 30 minutes
  (`RELEASE_STEP_TIMEOUT`), so half of that still ends a stuck wait well before a release would.
- **The fast path stays synchronous.** A forwarded or native lock-taking verb that gets its lock answers at once
  as today. Only when it is refused `lock-busy` does the run supervisor turn the request into a ticket
  (`state: running`), retry it detached until the ceiling, and settle the ticket; the head reads it with
  `request result`. A `lock-busy` refusal is retried only where the lock is taken before any effect; phase 5
  proves that per verb.
- **R5 (authority): no `fgos authority declare` is needed.** What a head may run is the session-host permission
  table (`session-host/head-permissions.v1`); the cage only narrows, and every new piece maps to an existing row
  (Authority map).
- **R6 (sequencing with plan 261124-1853-confinement-to-rust):** the mailbox bind removal (AC4, `[debt-ok]`) runs
  only when that plan is `done`; otherwise phase 6 records it as named debt and touches nothing (D4).
- **`fgos answer` from the secretary.** The secretary has no `answer` row, so the table answers `ask`; adding one
  would widen a persona row, which the discussion's non-goals forbid. The secretary records owner answers with its
  granted `questions answer` (allow, node). AC6's "`fgos answer` records" is proven as: the secretary's granted
  answer verb records through the socket, and `fgos answer` from the cage never writes inside it (it reaches the
  table and is decided there). Labeled assumption; if the live check shows the secretary truly needs the
  work-gate `answer`, that is a new grant and goes to the supervisor as coordination-help, never into this plan.

## Acceptance criteria

1. [core] Every lock refusal a head can receive names busy or unavailable with its cause; the catch-all
   `lock-acquire-unavailable` text is gone. Check: `rg -n "lock-acquire-unavailable" --glob '!plans/**'` returns
   nothing; `cargo test -p fgos-holder-lock` and `node --test test/runner/merge.test.mjs test/git/land-recovery.test.mjs` pass.
2. [core] A head verb that meets a busy lock waits on its ticket up to the ceiling, then succeeds or says
   `lock-busy` with the holder; land's abandon step never fails on a zero-wait try. Check:
   `cargo test -p fgos-run-supervisor --test head_request` and `cargo test -p fgos-supervision --test land` pass,
   including a held-merge-slot-during-abandon case and a ticket that waits then succeeds.
3. [core] With `.fgos` read-only, every read verb of the head permission table runs without a write and without a
   warning (question-store cache view, `.hot.tmp`). Check: `cargo test -p fgos --test questions_head` passes,
   including the read-only `.fgos` case; phase 2's report lists each read verb and its result.
4. [debt-ok] The cage's writable `mailbox.lock` and `runtime/mailbox` binds are removed and mail goes through the
   socket. Check: `rg -n "mailbox.lock|runtime/mailbox" src/runner/dispatch/confinement` finds no writable bind;
   `npm test` passes. Debt-ok because it waits on plan 261124-1853's footprint.
5. [core] The root of `write-git-unavailable` on `session write` publish is found and fixed, and the refusal
   carries the cause. Check: `cargo test -p fgos --test session_write_publish` passes with a case that reproduces
   the root; the diagnosis report sits in `plans/261129-0800-confined-heads-locks/reports/`.
6. [core] One live check from a real confined head per cause passes: a write against a held merge slot waits and
   lands; a read verb under read-only `.fgos` writes nothing; an owner answer from a confined secretary records.
   Check: `plans/261129-0800-confined-heads-locks/reports/` holds the live-check report with each ticket id and
   result.
7. [core] The head skills tell a head what to do with each code, and none sends a lock refusal to the owner.
   Check: `rg -n "lock-busy|lock-unavailable" core/skills/fgos-{supervisor,lead,secretary,shaping}` shows the
   handling line in each; `npm run build:skills` leaves no diff.
8. [core] From a freshly started head, a plain `fgos <verb>` reaches the window with no injected `--dir`
   (p-5a6z5fuoq2), a lead's `supervisor raise` and `friction record` are accepted (p-dbh2oykqk5), and a head whose
   worktree carries an untracked `.fgos/installation` still runs `supervisor raise` (E13). Each row is closed with
   that evidence, or fixed with one test if it still reproduces. Check: phase 4's report and
   `node --test test/scripts/fgos-shell-integration.test.mjs`.

Definition of done (L5): `npm test` and `cargo test --workspace` green on the integrated tree.

## Non-goals

- Making main less busy (rule writes-to-main owns that).
- Reaching `lead:SUPERVISOR` (p-ti6npmvown).
- Disk-space and `git recover` incidents (q-kmo7m6h2ga, q-yd6y7264jj).
- Widening any persona's permission rows; no persona gains a verb.
- Owning the cage bind code beyond AC4's removal: `src/runner/dispatch/confinement/**` belongs to plan
  261124-1853-confinement-to-rust.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Two lock refusal codes `lock-busy` / `lock-unavailable` replacing the catch-all | holder-lock | overlaps the `ScopeError::Acquire` display; survivor: holder-lock; retired: `packages/holder-lock/rust/src/scope.rs` catch-all `lock-acquire-unavailable` text |
| One busy ceiling `BUSY_CEILING_MS` | holder-lock | lowest layer shared by git land and the run supervisor |
| A lock-busy request turns into a ticket that waits up to the ceiling | run-supervisor/head-request.v1 | extends the ticket shape `release run` already uses; survivor: run-supervisor/head-request.v1; retired: the per-caller busy budgets in `apps/fgos/src/wiring/session_write_publish.rs` that the ticket wait replaces |
| Read verbs of the question store render without writing the view | questions | the view is written only by write verbs |
| The cage has one door for state (mail through the socket) | session-host/head-permissions.v1 | narrows the cage; no new row, no new writable path |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Name busy apart from broken](phase-01-lock-codes.md) | - | packages/holder-lock/rust/src/scope.rs, packages/holder-lock/rust/tests/scope_rank.rs, packages/holder-lock/contracts/holder-lock.port.v1.json, apps/fgos/src/wiring/gateway_control.rs, apps/fgos/src/wiring/dispatch_subs/recover.rs, packages/config/rust/src/locks.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/mailbox/rust/store/src/record/mod.rs, packages/execution/engine/src/accounts/state.rs, src/runner/merge.mjs, test/runner/merge.test.mjs, test/git/land-recovery.test.mjs, docs/platform/holder-lock/spec.md | 1 | done |
| 2 | [No state writes from read verbs](phase-02-read-only-reads.md) | - | packages/questions/rust/src/usecase.rs, packages/questions/rust/tests/**, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/questions_hook.rs, apps/fgos/tests/questions_head.rs, docs/platform/questions/spec.md, `apps/fgos/tests/questions_hook.rs`, `apps/fgos/src/routing.rs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json` | 1 | done |
| 3 | [Diagnose and fix write-git-unavailable](phase-03-write-git-cause.md) | - | apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, packages/git/rust/src/driver.rs | 1 | done |
| 4 | [Re-prove the head's own verbs](phase-04-own-verbs.md) | - | scripts/fgos-shell-integration.sh, test/scripts/fgos-shell-integration.test.mjs, src/session-host/head-grants.mjs, packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/forwarder.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs | 1 | done |
| 5 | [Busy waits on the ticket](phase-05-busy-waits.md) | 1, 3, 4 | packages/holder-lock/rust/src/lib.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/land.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, docs/platform/run-supervisor/spec.md, `apps/fgos/src/wiring/supervision.rs` | 2 | done |
| 6 | [Mailbox behind the socket](phase-06-mailbox-socket.md) | - | src/runner/dispatch/confinement/**, packages/mailbox/rust/store/src/hook/**, packages/session-host/contracts/head-permissions.v1.json, docs/platform/agent-confinement/spec.md | 1 | done |
| 7 | [Head skills, integration and live check](phase-07-skills-live.md) | 1, 2, 3, 4, 5, 6 | core/skills/fgos-supervisor/**, core/skills/fgos-lead/**, core/skills/fgos-secretary/**, core/skills/fgos-shaping/**, changelog.d/261129-0800-confined-heads-locks.md, `.agents/skills/fgos-supervisor/**`, `.agents/skills/fgos-lead/**`, `.agents/skills/fgos-secretary/**`, `.agents/skills/fgos-shaping/**`, `plugins/fgOS/skills/fgos-supervisor/**`, `plugins/fgOS/skills/fgos-lead/**`, `plugins/fgOS/skills/fgos-secretary/**`, `plugins/fgOS/skills/fgos-shaping/**` | 3 | done |

Lead's change during the run: phase 4 also writes `packages/run-supervisor/rust/src/head_request.rs` and its test, because E13's root is there (forwarded state verbs ran with the head's worktree as cwd; `reports/own-verbs.md`), so phase 5 now depends on phase 4.

Phase 6 closed as named debt (its gate: plan 261124-1853 is not `done`): [reports/mailbox-socket-debt.md](reports/mailbox-socket-debt.md).

Phase 5 done (land 293a28a86b): busy `session write` waits on its ticket up to `BUSY_CEILING_MS`; a land waits up to the ceiling for the merge slot at its start (a widen's inner land and a wake admission keep 30 s); abandon waits to the ceiling, delivered cleanup stays zero-wait (recorded deviation). Detail and test results: [reports/busy-waits.md](reports/busy-waits.md). Deferred to the closing report as named debt: `questions answer` meets the event-store lock as `event-store-lock-timeout` after 5 s, neither ticketed nor named busy (packages/event-store, outside this footprint); a `session write` whose publish-time slot wait (30 s) expires leaves its file written and the next write refused `write-path-dirty` (predates this plan).

Phase 7 done: skills landed (`38194f5c48`, `d41f2d74fc`), live check passed ([reports/live-check.md](reports/live-check.md)), full gate green on `5e317646fd` (ticket `c-1757-1795946611520`). Plan closed: [reports/lead-261129-1729-confined-heads-locks-closing.md](reports/lead-261129-1729-confined-heads-locks-closing.md).

Planner's reading of the table: phases in one wave share no path (phase 1 and phase 5 both write
`packages/git/rust/src/land.rs`, and phases 3 and 5 both write `session_write_publish.rs`, but in waves 1 and 2,
with 5 depending on 1 and 3). Phase 6 depends on no phase of this plan, only on plan 261124-1853 being `done`
(its own gate step). `fgos resource-check --plan` accepts the table: 7 units, 0 findings, waves 1-3 as written. The generated skill surfaces (`.agents/skills/`, `plugins/fgOS/skills/`)
are regenerated at land by `npm run build:skills`, never hand-edited. Plan dir writes (reports) belong to the lead.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree, before land | fgos release check --worktree <integration worktree> | lead |
| activate the landed release so live heads run the new code | fgos release run | supervisor |
| start a fresh probe lead head for AC6 and AC8 | fgos session start lead --name probe-confined-locks | supervisor |
| start a fresh probe secretary head for the answer check of AC6 | fgos session start secretary --name probe-confined-locks | supervisor |
| type each live-check command into a probe head | fgos session type <probe role> <command> | supervisor |
| read each probe head's screen for the evidence | fgos session read <probe role> | supervisor |
| hold the merge slot during the probe's write: land a scratch file at the same time | fgos land --paths plans/261129-0800-confined-heads-locks/reports/live-check-slot-holder.md --message "docs: live check slot holder" | supervisor |
| stop the probe heads after the check | fgos session stop <probe role> | supervisor |

The lead asks the supervisor for the supervisor rows with `fgos supervisor raise --kind coordination-help`, naming
these argvs and the live-check list of phase 7.

### Cleanup

Standing rule. In addition: the two probe heads are stopped by the supervisor after the live check, and the
scratch slot-holder report stays in the plan's `reports/` as evidence.

### Beyond the rule

None. No new grant, no writable cage path, no new component or decision kind, no locked-law change. AC4 is
`[debt-ok]` (D4) and its fallback (record debt when plan 261124-1853 is not `done`) is the standing debt-ok rule.

### Split

Smallest parallel pieces: four independent wave-1 phases by file boundary, the ticket wait after the code rename
it reads, the mailbox move gated on the sibling plan, and one integration phase. No staged releases: every phase
lands whole with its tests, and the single revert path is reverting the plan's land commits.

## Owner questions

None. The discussion settled D1-D4 and the marks; every remaining choice is inside the approved goal and decided
above.

## Outstanding questions

None

## Risks and rollback

| Risk | Proof point (validating) |
|---|---|
| Renaming the lock text breaks a caller that parses it (merge.mjs is the one prefix match found) | phase 1 `rg` for the old text and for `starts_with`/`startsWith` on lock errors; merge test |
| Retrying a forwarded verb after `lock-busy` repeats an effect | phase 5 proves per verb that `lock-busy` is emitted only before any effect; retry is limited to those verbs |
| A ticketed wait blocks the head's one-request-at-a-time slot for 15 minutes | the wait runs detached like `release run`; the socket stays free; head_request test |
| Read verbs stop refreshing the per-machine question view, leaving it stale after a sync from another machine | phase 2 names which door refreshes it after a remote fold and proves it |
| AC4 waits indefinitely on plan 261124-1853 | `[debt-ok]`: recorded as named debt, plan still reaches `done` |
| Live check finds no real contention | phase 7 forces it with the supervisor's concurrent scratch land; the unit tests own the deterministic proof |

Rollback: revert the plan's land commits on main (`git revert` of each), then `fgos release run` to activate the
reverted tree. No state migration is involved: refusal codes, ticket files and the view are all rebuilt by the
reverted code.
