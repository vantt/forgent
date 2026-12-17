---
contract: plan-v1
title: "The component authority check answers zero: true model values, one moved type, one moved sweeper"
status: draft
priority: P2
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
base: d722412dbd4e5be145da170b45355bd8abadab9f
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

Impact analysis: degraded. GitNexus is installed but its index is 1078 commits behind, and it answered "no callers
resolved" for symbols that have callers. The caller lists here come from `git grep`, and the compiler proves them.

## Choices

| Question | Choice | Why, and what was refused |
|---|---|---|
| What is a crate root in `hexagon`? | A root that holds only module, re-export and constant lines takes the value its modules share. When they do not share one, it is `entry`. So `land` is `infra` and `supervision` is `entry`. | The row prefers a model value, which changes no rule. The label hides no logic, because the file has none. `entry` is also the strictest value for importers: any crate outside `entry` that starts to depend on `supervision` is refused. Refused: the checker ignoring `pub mod`, a rule change that needs the owner. Refused: `infra` for `supervision`, which breaks `port-wiring` on its use-case modules. |
| Does the label lose a check? | Yes, and it is named: the Cargo dependencies of `supervision` are no longer judged on its root. | They were judged on a file that does not use them. Judging the file that does is row `p-y6kt3hpykj`. |
| How does `portfolio.rs` reach pending widens "through a port"? | `PendingWiden` moves into `portfolio.rs`, and the store imports it. | The domain owns the record and the adapter depends inward, which is what a port is for. A trait would have no caller, since `portfolio.rs` never reads the store. |
| `portfolio_verdict.rs` | Model value `domain` | It is pure, so the value describes it. |
| `admissible` | Moves to `pull_order.rs`, beside `commitment_hold` | Otherwise the layering of `portfolio.rs` would be clean only because the checker cannot see an inline path. |
| `wiring/land.rs` | `land` stops claiming it, so `host-surface` owns it like every other wiring file | Refused: moving the `Call` type for one file. |
| `ProcSweeper` | Moves to `fgos-process` | It is process work, and confinement cleanup really has no orchestration role, so a new value would be false. |
| `confinement/request/` | Path exception: ring `dispatcher` | It describes what the files do, and the ownership of confinement does not move. |
| Row `p-4vrkzdsrop` (identity crate root) | Stays its own row | It is about a `stack` exception for an optional Cargo dependency, it breaks no rule today, and it waits on its own question `q-o3phawkaug`. |

## Acceptance criteria

1. [core] `fgos coding authority check --all`, run in the branch worktree, prints `ok; 0 violation(s)` and
   `0 problem(s)`.
2. [core] No rule changed: `git diff <base> -- domains/coding/rust/src/authority packages/component-authority/model/layers.yaml`
   is empty.
3. [core] `portfolio.rs` depends on no outer file:
   `git grep -n "crate::pending\|crate::pull_order" -- packages/supervision/rust/src/portfolio.rs` finds nothing.
4. [core] Nothing is left at the old places: `git grep -n "pending::PendingWiden\|worker_home::ProcSweeper\|HomeSweeper" -- '*.rs'`
   finds nothing, and neither does a grouped import of those names from those modules.
5. [core] The sweep is proven where it now lives: `cargo test -p fgos-process --test all sweep` passes.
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
| land the branch | fgos land authority-violations-to-zero/plan | lead |
| land the closing report | fgos land --paths "plans/261218-0042-authority-violations-to-zero/**" --message "<message>" | lead |

The three `fgos coding authority declare --update` calls are not host steps. The unit that implements the phase runs
them in its own worktree. A lead has no permission row for that verb, so calling it there would file an owner question.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase and one land: the edits are small, the zero answer needs all of them, and the model and code share generated
files that two parallel branches would both rewrite. One revert undoes it, and nothing outside the branch is touched
before the land.

## Owner questions

None. No new component, no rule change and no locked law is involved.

## Risks and rollback

| Risk | Guard |
|---|---|
| `declare --update` replaces a whole field, so sending one exception drops the others | The phase sends the full current list plus the new lines and reads the diff |
| The sweeper changes behaviour while it moves: it sends SIGTERM and SIGKILL | The body moves unchanged, and a real-child test proves it stops what is inside the directory and spares what is outside |
| Draft plan `261217-2109-plan-contract-node-check-retired` edits the same model file, spec and views | No order is needed. The second to land rebases, keeps both hand edits and regenerates the views. 2109 removes one `supervision` exception, so read that list fresh. |
| `land` no longer lists its host wiring in the model | `docs/platform/land/spec.md` still names the file as its host wiring, and the crate stays owned by `land` |

Rollback: revert the land commit. No stored data, config or release changes.
