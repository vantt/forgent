---
contract: plan-v1
title: "A check compiles only the crates of the tree it checks"
status: draft
blockedBy: []
footprint:
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/rust/tests/golden.rs
  - packages/execution/engine/src/confinement/policy/resolver.rs
  - packages/execution/engine/tests/confinement_policy.rs
  - packages/execution/checkout/src/provision.rs
  - packages/execution/checkout/tests/checkout.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/head_request/build_tree.rs
  - packages/run-supervisor/rust/tests/head_ticket_verb.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/cleanup.yaml
  - core/config-standard/runner.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/config-schema/runner.schema.yaml
  - docs/platform/agent-confinement/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/run-supervisor/spec.md
  - changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md
  - plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory/**
source:
  - p-7uqio5zlge
  - p-7eksvudkbk
created: 2026-12-29
---

# A check compiles only the crates of the tree it checks

Mode: high-risk (hard gates: it changes a sandbox mount, and it deletes build output). Not smaller: a wrong mount breaks
every worker that writes, and a wrong clear leaves the fault in place without a sign.

## Outcome

Cargo decides by file time whether a crate is already built, and it names a workspace crate the same in every worktree.
When two worktrees share one build directory, a check can therefore compile against the other tree's crate. It then
fails on code the branch does not have, or passes although the branch's own code is wrong. After this plan:

- a worker, a lead and the host's verify of a unit each build in a directory inside the worktree they check;
- the pre-land verify and the release checks keep their one directory, which no confined agent can write, and it is
  cleared of the previous tree's crates before another tree uses it;
- Rust phases of one plan can run in parallel again.

## Facts found while planning

- **Reproduced** with cargo 1.99.0 on two small trees. B was written before A was built. B then ran A's program with
  nothing compiled. After touching only B's caller it failed `E0425: cannot find function`. After
  `cargo clean --workspace` in B it compiled and ran its own code.
- **Two shared directories**, both declared in Convention's `buildDirectories`:
  - `seat` (`.fgos/runtime/seat/cargo-target` of the main checkout). A write seat and a lead get it by a mount and
    `CARGO_TARGET_DIR` (`seat_target_resource`, `resolver.rs`). Every provisioned worktree also gets it through a line
    in its `.cargo/config.toml` (`point_cargo_at_seat_target`, `provision.rs`).
  - `release` (`.fgos/runtime/release/cargo-target`). `recipe_command` (`head_request.rs`) sets it for release checks
    and, since e780058db4, for a lead's ticketed `coding verify`. A release check makes a new checkout, so its files are
    newer than any artifact. The verify runs in the lead's own older worktree, which is what made it unsafe.
- **The census script** (`scripts/git-one-door-scan.mjs`) builds the Git addon through `scripts/lib/git-addon-stage.mjs`,
  which builds into `CARGO_TARGET_DIR`. It is right as soon as that directory is.
- **Prior art.** Commit 8444649fd2 (2026-12-06) made the seat directory because cargo in the cage's in-memory `/tmp`
  used 14 GB and a release check was killed. What it needed was a directory on disk; one shared by all trees was not
  the need. The rerun of a red check at the branch point already builds in its own checkout, for this same reason
  (`verify.rs`). `worktree_builds` already lists, trims and reaps every build directory declared under root `worktree`.
- **Cost, measured 2026-12-29 on fg-server2** (24 threads, load about 50, `cargo build --workspace --bins --lib --tests`;
  49 targets that link the ONNX library failed to link and are left out, so these are lower bounds): cold 7 min 38 s for
  304 crates; after clearing only the workspace crates 3 min 9 s for 56 crates; the clear itself 2.7 s; size 14 GB. Today
  the seat directory holds 45 GB, the release directory 41 GB, and 154 GB is free.

## Approach

1. **The `seat` build directory moves into the worktree.** Its declaration becomes root `worktree`, path
   `.fgos/runtime/cargo-target`. That path is ignored by Git in a fgOS project and is where the Git addon stage already
   lives. Cleanup finds it with no new rule.
2. **The cage binds that directory** read-write and names it in `CARGO_TARGET_DIR`: of the workspace for a write seat, of
   the one granted worktree for a lead. A head with no worktree grant keeps its own head directory. The setting
   `runner.confinement.seatTarget` keeps its name and its meaning (on or off).
3. **The host's verify of a unit** sets the same directory itself, over any inherited value, so an operator's own
   `CARGO_TARGET_DIR` cannot bring the fault back.
4. **The line in `.cargo/config.toml` goes away** with its writer: the two doors above name the directory.
5. **The gate directory remembers its tree.** Before a step builds there, the supervisor takes an exclusive lock on the
   directory and holds it until the step ends. If the recorded tree is another one, or none, it removes the record,
   clears the workspace crates, then writes the new record. A crash in between leaves no record, so the next step clears
   again. When clearing the workspace crates fails, the whole directory is cleared; when that fails too, the step is
   refused by name and never builds.
6. **The old shared directory** stays declared as a leftover (`seat-shared`), listed with worktree builds, so it is
   removed once nothing was built in it for `cleanup.ttlDays` days, or trimmed earlier below the disk floor.
   `cleanup.seatTargetBudgetGb` (20) becomes the budget of each worktree's directory, as it is for heads.

Rejected:

- Clearing the seat directory per tree too: workers build at the same time, so one would wait for or clear the other.
- The gate building in the worktree's directory: a confined worker can write there, and agent-confinement spec 9.5 keeps
  worker output out of what the gates trust.
- One gate directory per worktree: about 14 GB each beside the seat's, to save about 3 minutes when the tree changes.
- Cargo's checksum freshness: not stable in 1.99, and it does not stop one build replacing another's binaries mid-test.
- `<worktree>/target`: a project that does not ignore that path would see its worktree become dirty.

| Risk | Level | What proves it |
|---|---|---|
| The mount is missing or read-only in the cage, because `.fgos` is bound read-only there | high | criteria 1 and 3: resolver tests on the order, and the caged lead scene of `supervision_verbs.rs`, which the host runs |
| Disk: each active worktree holds about 14 GB or more | high | bounded by the budget (20 GB each), removal with the worktree, `session stop`, and the 20 GB floor trim; criterion 5. About 8 active worktrees fit in today's free space before the floor trim starts |
| The first build in a new worktree is cold, about 8 minutes on a loaded machine | medium | criterion 6 measures it; narrow tests build less; `verify.compileCache` stays available |
| The gate directory is cleared while another step uses it | medium | criterion 4: the lock |
| A worker started by the old release still uses the old directory | low | it is only removed when idle for `ttlDays` and unused |

impact-analysis: degraded, callers were read with `rg` and not with the graph tool. `build_directory("seat")` has three
callers outside tests (resolver, provision, `wiring/worktree.rs`); `recipe_command` has two, both in `head_request.rs`;
`targets::list` has one.

## Acceptance criteria

1. [core] A write seat and a lead with a worktree get `CARGO_TARGET_DIR` inside their own worktree, bound read-write; two
   seats in two worktrees get two directories; no seat gets a directory of the main checkout. Command:
   `cargo test -p fgos-execution-engine --test confinement_policy`.
2. [core] With the shared directory filled first by tree A, the host's verify of a unit in tree B compiles and runs only
   B's crate, also when the caller's environment names the shared directory, and also when both run at once. A test with
   real cargo and two small trees shows it. Command: `cargo test -p fgos unit_run_host`.
3. [core] A new worktree has no `target-dir` line from fgOS and stays clean, and a caged lead can write its build
   directory and nothing else of `.fgos`. Commands: `cargo test -p fgos-checkout`,
   `cargo test -p fgos --test supervision_verbs`.
4. [core] A gate step for tree B, in the gate directory tree A filled first, compiles only B's crates; a second step for
   B compiles nothing again; two steps never build there at once; a step whose directory cannot be cleared is refused by
   name and runs nothing. Command: `cargo test -p fgos-run-supervisor`.
5. [core] `fgos worktree targets` lists a worktree's directory and the old shared one as `build`; both are reaped when
   idle for `cleanup.ttlDays`; each worktree's directory is trimmed to `cleanup.seatTargetBudgetGb`; a directory in use
   is kept. Command: `cargo test -p fgos-distribution --test targets`.
6. [core] Warm and cold build time and disk use are measured after the change in two worktrees and written beside the
   figures above in `reports/`.
7. [core] The census script, run with the variable a seat gets, builds the addon from its own tree when the old shared
   directory holds another tree's crates; the run is recorded in `reports/`.
8. [core][live-proof: supervisor] On an activated release that carries this change, two Rust worker runs of different
   worktrees run at the same time and each log names only crates of its own worktree.

## Non-goals

- A person's or a planner's own cargo in a directory they share between checkouts: `p-tcoqmfrcsw` and `p-hfsheqt3j7`.
- A total budget over all build directories: `p-xoobrrz2f4`.
- Adopting the compile cache: `p-5bfotvajc3`.
- Letting read-only checkers build: `p-p3k655czmx`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `seat` declared under root `worktree`; leftover `seat-shared` | convention | at: packages/convention/contracts/convention.rules.v1.json; survivor: convention; retired: the shared `seat` directory |
| The gate directory's record of its tree, its lock and its clear | run-supervisor | at: packages/run-supervisor/rust/src/head_request/build_tree.rs; used only by `recipe_command` |
| The listing and trim of worktree build directories | packaging-distribution | at: packages/distribution/rust/src/targets.rs; survivor: packaging-distribution; retired: kind `seat` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Each worktree builds in its own directory](phase-01-each-worktree-builds-in-its-own-directory.md) | - | packages/convention/contracts/convention.rules.v1.json, packages/convention/rust/tests/golden.rs, packages/execution/engine/src/confinement/policy/resolver.rs, packages/execution/engine/tests/confinement_policy.rs, packages/execution/checkout/src/provision.rs, packages/execution/checkout/tests/checkout.rs, packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/unit_run_host/verify.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-standard/runner.yaml, core/config-schema/cleanup.schema.yaml, core/config-schema/runner.schema.yaml | 1 | draft |
| 2 | [The gate directory holds one tree's crates](phase-02-the-gate-directory-holds-one-trees-crates.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/head_request/build_tree.rs, packages/run-supervisor/rust/tests/head_ticket_verb.rs, packages/run-supervisor/rust/tests/head_request.rs | 1 | draft |
| 3 | [Integrate, measure and record](phase-03-integrate-measure-and-record.md) | 1, 2 | docs/platform/agent-confinement/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/run-supervisor/spec.md, changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md, plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory/** | 2 | draft |

Until this plan's release is active, the fault it fixes can hit its own two parallel phases. The lead runs their Rust
builds one after the other, and makes a new worktree at the commit just before the pre-land verify.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |

### Cleanup

Standing rule. The old shared directory (45 GB on fg-server2) goes by itself once idle for `cleanup.ttlDays` days.

### Beyond the rule

| item | question |
|---|---|
| Sandbox: a write seat and a lead lose write access to the directory all worktrees share and gain it to `.fgos/runtime/cargo-target` of their own worktree | the approval question of this plan |
| Narrower than the row's "the census script builds only from the crates of the tree it checks": true in a worker, a lead and the gates; a person's shell with its own shared `CARGO_TARGET_DIR` stays with `p-tcoqmfrcsw` | the approval question of this plan |

### Split

One land in one release, cut by component: the two directories have different owners and share no decision. The way back
is a revert, because build output is the only state touched outside Git.

## Owner questions

Only the approval question (its id is written here once asked).

## Reality check

Pending: a fresh reader and a red team read the landed draft.

## Risks and rollback

Revert the merge and activate a release without it. Seats then use the shared directory again; cargo rebuilds what was
removed. Worktrees made in between have no `target-dir` line, which only means that a cargo run by hand there builds in
the worktree's own `target`. No source, record or configuration value is changed by this plan.
