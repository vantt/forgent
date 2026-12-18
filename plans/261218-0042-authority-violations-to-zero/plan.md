---
contract: plan-v1
title: "The component authority check answers zero: true model values, one moved type, one moved sweeper"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261218-0042-authority-violations-to-zero/**
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/pending.rs
  - packages/supervision/rust/src/pull_order.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/process/rust/src/lib.rs
  - packages/process/rust/src/sweep.rs
  - packages/process/rust/tests/all.rs
  - packages/process/rust/tests/sweep.rs
  - packages/execution/engine/src/transport/worker_home.rs
  - packages/execution/engine/src/transport_round/round.rs
  - packages/execution/engine/src/confinement/cleanup/host.rs
  - packages/execution/engine/src/confinement/cleanup/mod.rs
  - packages/execution/engine/tests/transport.rs
  - packages/execution/engine/tests/transport_round.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/unit_run_host/terminal.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - docs/platform/component-authority/spec.md
  - docs/platform/process/spec.md
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/README.md
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
base: c0d3ec1f4f43778f86475d6f97749b80722163b3
source:
  - p-qshb4uhujq
created: 2026-12-18
---

# The component authority check answers zero

## Outcome

`fgos coding authority check --all` answers no violation and no problem. Today it refuses with 20 violations and 3
problems, all old. After this plan a refusal means something new broke, so nobody has to compare it with a known list.
No rule of the checker changes.

## Facts

Read on 2026-12-18 at `d722412dbd`. "Prototype" below is a throwaway clone with the model edits of this plan, the moved
`PendingWiden` type and the changed import in `cleanup/host.rs`: the activated checker answered
`ok; 0 violation(s), 0 problem(s), 2201 covered file(s)` there, `fgos-supervision` compiled, and the 28 tests over the
real model passed. The sweeper module itself was not written in it, and `admissible` was not moved.

| Group | What the check reports | What the code shows |
|---|---|---|
| Crate roots (12 violations) | `packages/supervision/rust/src/lib.rs` and `packages/land/rust/src/lib.rs`, both use-case, import infra | Both files hold `pub mod` lines only (land adds one `include_str!` constant). The checker also pins every Cargo dependency of a crate on its root file (`check/cargo.rs`). Only `apps/fgos` depends on either crate. |
| `portfolio.rs` (2) | Domain file imports `pending.rs` (infra) and `portfolio_verdict.rs` (use-case) | It takes from `pending.rs` one plain record, `PendingWiden`, and never calls the store. `portfolio_verdict.rs` does no I/O: it builds facts and asks `write-scope`, `graph` and `resource-referee`, all kernel. |
| A dependency the check does not see | nothing | `portfolio.rs` also calls `crate::pull_order::commitment_hold` inline, in `admissible`. `pull_order.rs` is a use-case file. The only caller of `admissible` outside tests is `supervisor.rs`. |
| `wiring/land.rs` (3, one edge) | Owned by `land`, imports `crate::routing::Call` of the host surface | Its own header calls it the composition root. About 25 other files in `apps/fgos/src/wiring/` import the same type and belong to `host-surface`. `land` is the only component that claims a wiring file. |
| Confinement cleanup (1) | `cleanup/host.rs` (ring none) imports `ProcSweeper` from the transport (dispatcher) | `ProcSweeper` finds and stops the processes that run from inside a directory. It uses only `fgos-process` and knows nothing of a run. |
| Confinement request (2) | `request/build.rs` and `request/launch.rs` (ring none) import accounts and transport (dispatcher) | These files build and prepare the request of one run. `execution-core` already lists "confinement request assembly" among what it owns. Nothing in `cleanup/`, `driver/` or `policy/` imports `request/`. |
| `CTR003` (1 problem) | Provider `runner`, consumer `host-surface` | `runner` holds documents only. The contract's path is `packages/execution/engine/src/assignment_runner/`, owned by `execution-core`, and `apps/fgos` imports it. |
| `CTR006` (1 problem) | Consumer `host-surface` | The one place that enforces the contract names its path: `assignment_runner/legality.rs`, in `execution-core`. Nothing in `apps/` names it. |
| `human-gate-event-payloads.v1` (1 problem) | Consumer `event-store` | The event store names only the streams file (`packages/event-store/contracts/consumers.v1.json`). Nothing outside `human-gate` reads the payloads file. |

Prior art: owner answer `q-rvwbfgqkyh` (A, 2026-12-02) keeps model values true, forbade relabelling files to pass a
rule, and sends a file that mixes logic and I/O to a code split. `p-rdl2guk75f` (done) settled the direction of the
`hexagon` rule on 2026-12-14. A module root marked `entry` already exists: `packages/execution/node-addon/src/lib.rs`.

`declare` and owner approval, read in `domains/coding/rust/src/authority/declare.rs` (`declare`, the call to
`require_answered`): only a new component row (`--kind component` without `--update`) needs `--approved-by <q-id>`.
`--update` of a component's `paths`, `exceptions` or values needs no approval, and neither does a contract or door row.
So this plan's three `--update` calls need no `--approved-by`. What does need the owner is the choice of the two
crate-root values, because of `q-rvwbfgqkyh`; the owner answered it in `q-s74xar5r3e` (Owner questions).

Measured again on 2026-12-18 at `62d616d93d`: still `refused; 20 violation(s)`, `3 problem(s)`, 2219 covered files.

Refreshed on 2026-12-18 at `c0d3ec1f4f`, after plan 261218-1003 (coach transcript grant) landed: the same 20 violations
and 3 problems, 2221 covered files. Of this plan's files only `packages/execution/engine/tests/transport_round.rs`
changed (a `transcripts` field in three grant literals); every symbol named here is still where the plan says.

Impact analysis: degraded. GitNexus is installed but its index is 1078 commits behind, and it answered "no callers
resolved" for symbols that have callers. The caller lists here come from `git grep`, and the compiler proves them.

## Choices

| Question | Choice | Why, and what was refused |
|---|---|---|
| What is a crate root in `hexagon`? | The owner answered `q-s74xar5r3e` A on 2026-12-18: a root that holds only module, re-export and constant lines takes the value its modules share, and `entry` when they share none. That makes `land` `infra` and `supervision` `entry`. | Both labels relabel files, and `q-rvwbfgqkyh` (A) forbids relabelling only to pass a rule, so the owner chose. The case for A is that the label hides no logic, because the file has none, and `entry` is the strictest value for importers. `infra` for `supervision` is refused in every option, because it breaks `port-wiring` on its use-case modules. |
| Does the label lose a check? | Yes, and it is named: the Cargo dependencies of `supervision` are no longer judged on its root. | They were judged on a file that does not use them. Judging the file that does is row `p-y6kt3hpykj`. |
| How does `portfolio.rs` reach pending widens "through a port"? | `PendingWiden` moves into `portfolio.rs`, and the store imports it. | The domain owns the record and the adapter depends inward, which is what a port is for. A trait would have no caller, since `portfolio.rs` never reads the store. |
| `portfolio_verdict.rs` | Model value `domain` | It is pure, so the value describes it. |
| `admissible` | Moves to `pull_order.rs`, beside `commitment_hold` | Otherwise the layering of `portfolio.rs` would be clean only because the checker cannot see an inline path. |
| `wiring/land.rs` | `land` stops claiming it, so `host-surface` owns it like every other wiring file | Refused: moving the `Call` type for one file. |
| `ProcSweeper` | Moves to `fgos-process` | It is process work, and confinement cleanup really has no orchestration role, so a new value would be false. |
| `confinement/request/` | Path exception: ring `dispatcher` | It describes what the files do, and the ownership of confinement does not move. |
| Row `p-4vrkzdsrop` (identity crate root) | Stays its own row | It is about a `stack` exception for an optional Cargo dependency, it breaks no rule today, and it waits on its own question `q-o3phawkaug`. |

## Land gates

Two gates stand at the land. Both are known now, so neither is a surprise to the lead.

**The Iron Law.** Four files of this plan are in the `iron-law` path class (`packages/execution/engine/src/**`,
`.fgos/config.yaml` `riskPaths`): `transport/worker_home.rs`, `transport_round/round.rs`, `confinement/cleanup/host.rs`
and `confinement/cleanup/mod.rs`. `ironLaw.level` is `ask`, so `fgos land` refuses `iron-law-unacknowledged` unless
the caller types `--acknowledge-iron-law` (`land_consent` in `apps/fgos/src/wiring/human_gate.rs`, `iron_law` in
`packages/human-gate/rust/src/risk.rs`). Nothing checks that word, which is row `p-mi3rofswm7`; this plan does not
duplicate that row.

Does the law apply? Its premise is a behaviour change, and a failing test written first catches it. This plan changes no
behaviour in those files. The sweeper body moves out unchanged, two files change only a `use` line, and one changes a
comment. So no honest test fails first. What the law protects is still owed, though: proof of the behaviour comes
before the code moves. Phase 1 therefore commits a real-child test of the sweep against today's
`worker_home::ProcSweeper` alone, as the first commit of the branch, and only then moves the code and the test. The
evidence is three commands the lead runs, and a reviewer can re-run them:

| id | Command | Holds when |
|---|---|---|
| E1 | `git diff --name-only <base> <first branch commit>` | it lists only `packages/execution/engine/tests/transport.rs` |
| E2 | at the first branch commit, `cargo test -p fgos-execution-engine --test all transport::a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside` | green |
| E3 | `git diff --color-moved=plain <base> HEAD -- packages/execution/engine/src` | every removed line of `worker_home.rs` other than the trait name reappears moved in `packages/process/rust/src/sweep.rs`; the other three files change only `use` lines and one comment |

The flag is not in the land argv. When the land refuses `iron-law-unacknowledged`, the lead runs E1 to E3 and follows
the answer to `q-vbkeomroqe` (A, 2026-12-18): only when all three hold does it re-run the land with `--acknowledge-iron-law`
and puts the output of E1 to E3 in the closing report. When any check fails, it raises
`coordination-help` with the output and does not type the flag.

**Merge consent.** The diff writes paths of high-risk classes (`iron-law`, and `cores` plus `contracts` through
`packages/git/contracts/mutation-census.v1.json`), so the policy answer is not `auto`. From an agent channel,
`merge_consent` (`packages/human-gate/rust/src/ops.rs`) asks once and refuses `merge-consent-missing`, naming a `q-` id
bound to the diff digest. That is the normal owner gate, not a plan defect: the lead puts the id in its report, raises
`coordination-help`, and waits, and only this land waits. Plan `261218-1049-merge-consent-plan-footprint`, which would
grant this from the admitted footprint, comes after this plan in the chain, so it cannot help here.

## Acceptance criteria

1. [core] `fgos coding authority check --all`, run in the branch worktree, prints `ok; 0 violation(s)` and
   `0 problem(s)`.
2. [core] No rule changed: `git diff <base> -- domains/coding/rust/src/authority packages/component-authority/model/layers.yaml`
   is empty.
3. [core] `portfolio.rs` depends on no outer file:
   `git grep -n "crate::pending\|crate::pull_order" -- packages/supervision/rust/src/portfolio.rs` finds nothing.
4. [core] Nothing is left at the old places: `git grep -n "pending::PendingWiden\|worker_home::ProcSweeper\|HomeSweeper" -- '*.rs'`
   finds nothing, and neither does a grouped import of those names from those modules.
5. [core] The sweep is proven where it now lives: `cargo test -p fgos-process --test all sweep` passes, and the proof
   came before the move: E1 and E2 of Land gates hold.
6. [core] `docs/platform/component-authority/spec.md` section 7 answers the crate-root question.
7. [core] Each new `exceptions` line in the model has a `reason` that says what the file does.

## Non-goals

- No change to the checker, its readers or its rules. What the reader cannot see is row `p-y6kt3hpykj`.
- No split of the `supervision` crate, and no work on the identity crate root (`p-4vrkzdsrop`).
- No new way to declare consumers the check cannot see (`p-prmd22ehtl`).
- No behaviour change: what is admitted, recorded, stopped or landed stays the same.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `PendingWiden` in the domain file | supervision | survivor: supervision; retired: the definition in `packages/supervision/rust/src/pending.rs` |
| `admissible` beside the commitment rule | supervision | survivor: supervision; retired: the function in `packages/supervision/rust/src/portfolio.rs` |
| `DirSweeper` and `ProcSweeper` | process | at: packages/process/rust/src/sweep.rs; survivor: process; retired: `HomeSweeper` and `ProcSweeper` in `packages/execution/engine/src/transport/worker_home.rs` |
| the crate-root answer | component-authority | decision entry in `docs/platform/component-authority/spec.md` section 7 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Move the two misplaced pieces and correct the model](phase-01-true-values-and-two-moves.md) | - | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/pending.rs, packages/supervision/rust/src/pull_order.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/tests/portfolio.rs, packages/process/rust/src/lib.rs, packages/process/rust/src/sweep.rs, packages/process/rust/tests/all.rs, packages/process/rust/tests/sweep.rs, packages/execution/engine/src/transport/worker_home.rs, packages/execution/engine/src/transport_round/round.rs, packages/execution/engine/src/confinement/cleanup/host.rs, packages/execution/engine/src/confinement/cleanup/mod.rs, packages/execution/engine/tests/transport.rs, packages/execution/engine/tests/transport_round.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/unit_run_host/terminal.rs, apps/fgos/tests/backlog_checkpoint.rs, docs/platform/component-authority/spec.md, docs/platform/process/spec.md, packages/git/contracts/mutation-census.v1.json, docs/platform/README.md, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/governance.md, docs/platform/system-overview/spec.md | 1 | draft |

The phase's capability is `code:implement`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch, with no Iron Law flag | fgos land authority-violations-to-zero/plan | lead |
| after E1 to E3 hold (`q-vbkeomroqe` A): land again with the acknowledgement | fgos land authority-violations-to-zero/plan --acknowledge-iron-law | lead |
| when a check of E1 to E3 fails, or on `merge-consent-missing` | fgos supervisor raise --kind coordination-help --ref plan:261218-0042-authority-violations-to-zero --reason "<refusal code, q- id, E1-E3 output>" | lead |
| land the closing report | fgos land --paths "plans/261218-0042-authority-violations-to-zero/**" --message "<message>" | lead |

The three `fgos coding authority declare --update` calls are not host steps. The unit that implements the phase runs
them in its own worktree. A lead has no permission row for that verb, so calling it there would file an owner question.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Two crate roots get model values; `q-rvwbfgqkyh` forbids relabelling only to pass a rule | q-s74xar5r3e (answered A) |
| A plan-specific fallback at land: acknowledge the Iron Law on evidence E1 to E3 | q-vbkeomroqe (answered A) |

Both are answered.

### Split

One phase and one land: the edits are small, the zero answer needs all of them, and the model and code share generated
files that two parallel branches would both rewrite. One revert undoes it, and nothing outside the branch is touched
before the land.

## Owner questions

- `q-s74xar5r3e`: 12 of 20 authority violations are two mod-only crate roots: label them in the model, or change the
  checker? Answered A on 2026-12-18: label each root by what it holds.
- `q-vbkeomroqe`: Four Iron Law files change with no behaviour change: may the lead acknowledge at land on named
  evidence? Answered A on 2026-12-18: acknowledge on checked evidence, only on this plan's own land.

No new component and no locked law is involved. The three `declare --update` calls need no `--approved-by` (Facts).

## Order

This plan goes first. The chain is: this plan, then `261218-1049-questions-gate-answer-boundary` (it shares
`components.yaml`, the census and the five platform views), then `261218-1049-merge-consent-plan-footprint`.
`261217-2109-plan-contract-node-check-retired` also writes `components.yaml`, `component-authority/spec.md`, the census
and the views, and it waits on `261217-2108` already, so it comes after this plan too. This plan therefore keeps
`blockedBy: []`. Each later plan carries `blockedBy: [261218-0042-authority-violations-to-zero]`, which its own planner
sets, since this planner writes only its own directory. A later plan rebases on this land, re-reads the `supervision`
exceptions (2109 removes one), and regenerates the views instead of merging them by hand.

## Risks and rollback

| Risk | Guard |
|---|---|
| `declare --update` replaces a whole field, so sending one exception drops the others | The phase sends the full current list plus the new lines and reads the diff |
| The sweeper changes behaviour while it moves: it sends SIGTERM and SIGKILL | The body moves unchanged, and a real-child test proves it stops what is inside the directory and spares what is outside |
| Other plans write the same files | Order, below |
| `land` no longer lists its host wiring in the model | `docs/platform/land/spec.md` still names the file as its host wiring, and the crate stays owned by `land` |

Rollback: revert the land commit. No stored data, config or release changes.
