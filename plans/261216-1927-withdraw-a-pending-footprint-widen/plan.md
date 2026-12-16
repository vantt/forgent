---
contract: plan-v1
title: "A wrong footprint widen can be withdrawn, and never blocks a checkpoint"
status: done
priority: P1
blockedBy: []
footprint:
  - plans/261216-1927-withdraw-a-pending-footprint-widen/**
  - packages/supervision/rust/src/pending.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/portfolio_verdict.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/portfolio_verdict.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/resource_check.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/run-supervisor/rust/src/head_ticket.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/platform/run-supervisor/spec.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-lead/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - packages/git/contracts/mutation-census.v1.json
  - changelog.d/261216-1927-withdraw-a-pending-footprint-widen.md
source:
  - p-7qnyzwo3wa
created: 2026-12-16
lead: head:lead-forgent-261216-1927-withdr-f454e
host: fg-server2-jdp2bv
base: d02558c8edcf88d514ae9fb39fa42c239cb4692b
---

# A wrong footprint widen can be withdrawn, and never blocks a checkpoint

## Outcome

A lead (for its own plan) or the supervisor takes back paths of a pending widen with one call,
`fgos supervisor widen <plan-dir> --phase <id> --path <p> --withdraw`. A widen that would make the plan break its own
rules is refused when it is asked for. One that is already queued no longer stops `fgos backlog checkpoint`: the
checkpoint leaves it out, names it, and lands everything else. When a commit is still refused, a head reads the hook's
full ERROR lines, not only the first line of the refusal.

## What exists today

| Fact | Where |
|---|---|
| A widen is one file per call under `.fgos/runtime/pending-widens/<dir>/`. The store can record, read and clear; nothing withdraws. | `PendingStore`, `packages/supervision/rust/src/pending.rs` |
| Lands no longer write widens. Since 2026-12-16 only the checkpoint does, so one bad widen now stops every checkpoint instead of the lands of its own plan. | `render`, `apps/fgos/src/wiring/backlog_checkpoint.rs` |
| The widen door already refuses a guarded path on a fast plan. The stuck `.fgos/config.yaml` entry got in because the check skipped `.fgos/` paths until commit `38d163f3ae` (2026-12-16). That part of the row is done and has a test. | `fast_lane_not_small`, `portfolio.rs` |
| The widen door does not check for one path in two phases of the same wave (`exclusion-in-one-layer`), the first incident of the row. | `run_widen`, `apps/fgos/src/wiring/supervision.rs` |
| Widens of a `done` plan are kept on purpose (`fd0360e988`): they record what the plan wrote, and a closing land may still need them. | `text_with_pending`, `portfolio.rs` |
| The host prints the ERROR lines. Two readers of its stderr keep only the line that starts with `fgos: `, and the reply is then cut to 300 characters. | `read_answer` in `forwarder.rs`; `refusal_of` in `head_ticket.rs`; `loggable_detail` in `head_request.rs` |

Prior art: `git log -S'pending-widens'` shows no withdraw ever existed. GitNexus is present but does not know
`text_with_pending`, so its answer is not used; callers were traced with `rg`.

## Decisions

| Choice | Chosen | Rejected, and why |
|---|---|---|
| Door | a `--withdraw` switch on `supervisor widen` | A new verb: it needs its own permission rows, head frame and relay route for the same plan, phase and path arguments. The switch inherits "a lead only for its own plan" unchanged. |
| What is named | phase and paths; every path must be pending in that phase, else `pending-widen-not-found` and nothing changes | An entry id: nobody sees one today. The whole phase: it would drop good paths with the bad one. |
| When it is allowed | at any plan status, even when the plan directory is gone | Only `ready` or `running`: the entry that blocks checkpoints today belongs to a `done` plan. |
| Race with a checkpoint | the withdraw holds the work-item record lock, which a checkpoint holds from its read to its clear | No lock: a withdraw could answer success while the checkpoint lands the path. |
| Queued widen that breaks the plan | kept pending and named while the plan is open; removed and named once `plan.md` says `done` or `withdrawn` | Dropping every widen of a closing plan, as the row's note suggests: it undoes `fd0360e988` and loses the record of valid paths. Dropping on an open plan: the lead would lose a path without being asked. |
| Rule for "breaks the plan" | one host function used by both the door and the checkpoint: the fast-lane rules, plus blocking findings of the resource referee that the plan did not have before this widen | A second overlap rule: the referee is the only judge. Counting old findings: a plan broken elsewhere could then not be widened. |

## Acceptance criteria

1. [core] `supervisor widen <dir> --phase <id> --path <p> --withdraw` removes exactly the named pending paths, keeps the
   other paths of the same entry, and makes no commit; afterwards `supervisor footprint` no longer lists them
   (`cargo test -p fgos --test supervision_verbs`).
2. [core] A withdrawn widen does not enter the next checkpoint's `plan.md` (`cargo test -p fgos --test backlog_checkpoint`).
3. [core] A path that is not pending in that phase refuses `pending-widen-not-found` and changes nothing; a withdraw works
   on a `done` plan (`cargo test -p fgos --test supervision_verbs`).
4. [core] A lead withdraws only for its own plan (`plan-not-own` otherwise), the supervisor for any plan, and
   `--withdraw` with `--criterion` is `bad-args` (`cargo test -p fgos-run-supervisor`).
5. [core] A widen that puts one path into two unfinished phases of the same wave is refused `widen-breaks-plan`, naming
   the phases and the path, and records nothing (`cargo test -p fgos --test supervision_verbs`).
6. [core] With one breaking and one valid widen queued on two plans, the checkpoint lands the valid one and names the
   other in `warnings`; the breaking one stays pending on an open plan and is removed on a closed plan
   (`cargo test -p fgos --test backlog_checkpoint`).
7. [core] A head that gets a refusal of several lines reads all of them, up to 1024 characters, both in a direct reply and
   in a ticket (`cargo test -p fgos-session-host` and `cargo test -p fgos-run-supervisor`).
8. [core] The supervision, work-state and run-supervisor specs and the lead and supervisor skills describe the above
   (read the sections phase 3 names).

## Non-goals

- Removing a path already written into `plan.md`: that narrows a landed footprint and stays a plan edit.
- Sharing pending widens between machines (settled limit, supervision spec 4.2).
- Running the Node plan check inside the checkpoint. Other contract errors still refuse the commit, now with their text.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| withdraw of pending paths (`PendingStore::withdraw`, `widen --withdraw`) | supervision | grows the existing store and door |
| one judge of a widen against its plan's rules | supervision | survivor: packages/supervision/rust/src/portfolio_verdict.rs; retired: the phase-unit builder and default ruleset in apps/fgos/src/wiring/resource_check.rs, which move there |
| `withdraw` argument of the `supervisor widen` frame | run-supervisor/head-request.v1 | grows an existing frame |
| one reader of a host refusal printed on stderr | session-host | survivor: packages/session-host/rust/src/forwarder.rs; retired: the stderr parsing inside `refusal_of` in packages/run-supervisor/rust/src/head_ticket.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Withdraw, refuse and skip a wrong widen](phase-01-withdraw-refuse-and-skip.md) | - | packages/supervision/rust/src/pending.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/portfolio_verdict.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/portfolio_verdict.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/resource_check.rs, apps/fgos/src/routing.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/contracts/head-request-refusals.v1.json | 1 | done |
| 2 | [A head reads the whole refusal](phase-02-whole-refusal.md) | - | packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/forwarder.rs, packages/run-supervisor/rust/src/head_ticket.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs | 1 | done |
| 3 | [Specs, skills and integration](phase-03-docs-and-integration.md) | 1, 2 | docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/run-supervisor/spec.md, core/skills/fgos-lead/SKILL.md, core/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-lead/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-lead/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, packages/git/contracts/mutation-census.v1.json, changelog.d/261216-1927-withdraw-a-pending-footprint-widen.md | 2 | done |

Phases 1 and 2 are `code:implement`, each reviewed (`code:review`) before it merges into the plan branch; phase 3 is
`code:implement`, then `code:test` for the gate.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land withdraw-a-pending-footprint-widen/plan | lead |
| land the closing report | fgos land --paths "plans/261216-1927-withdraw-a-pending-footprint-widen/**" --message "<message>" | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Two independent code phases in parallel and one land: the pieces share no file, and nothing is released in between.

## Owner questions

None.

## Risks and rollback

- **The fix reaches plain `fgos` only after a release is activated.** Until then the queued `.fgos/config.yaml` widen of
  the closed plan `261215-1738-fast-p-ul4fzg7m7f` keeps refusing checkpoints. The first checkpoint on the new release
  removes it without a hand delete.
- **A held widen of an open plan stays until someone acts.** Every checkpoint names it, and the lead withdraws it.
- **A withdraw during a long checkpoint answers `lock-busy`.** Nothing has changed; the caller retries.
- `docs/platform/supervision/spec.md` is also in the footprint of `261216-1503-rows-duplicate-threshold-measured-with-advice`
  (section 4.3 only); this plan edits 4.2 and section 8.
- Rollback: revert the land commit. The format of the pending files does not change.
