---
contract: plan-v1
title: "A check compiles only the crates of the tree it checks"
status: draft
blockedBy: []
footprint:
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/rust/src/rules.rs
  - packages/convention/rust/src/lib.rs
  - packages/convention/rust/tests/golden.rs
  - packages/execution/engine/src/confinement/policy/resolver.rs
  - packages/execution/engine/tests/confinement_policy.rs
  - packages/execution/engine/src/unit_run/verify.rs
  - packages/execution/engine/src/unit_run/job.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/checkout/src/provision.rs
  - packages/execution/checkout/tests/checkout.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - apps/fgos/src/wiring/unit_run_host/tests/mod.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/cleanup.yaml
  - core/config-standard/runner.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/config-schema/runner.schema.yaml
  - packages/host-runtime/contracts/command-manifest.json
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/head_request/build_tree.rs
  - packages/run-supervisor/rust/tests/head_ticket_verb.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - docs/platform/agent-confinement/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/convention/spec.md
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

- a worker, a lead and the host's verify of a unit each build in a directory that belongs to the worktree they check;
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
  (`verify.rs`). Convention already declares one directory per worktree name, kind `lane`
  (`<project>-worktrees/targets/<name>`): cleanup reaps it once the worktree is gone and takes it first below the disk
  floor. A head's own directory sits beside it, so binding a place there into a cage is known to work. All 75 linked
  worktrees of this project lie directly in `<project>-worktrees`.
- **Path crates outside the workspace.** This repository patches `saphyr-parser` and `arraydeque` to
  `packages/yaml-doc/third-party`, which the workspace excludes. `cargo clean --workspace` leaves such a crate in place,
  and the next tree links it (reproduced by both readers). `cargo metadata` lists each path crate with a null `source`.
- **Cost, measured 2026-12-29 on fg-server2** (24 threads, load about 50, `cargo build --workspace --bins --lib --tests`;
  49 targets that link the ONNX library failed to link and are left out, so these are lower bounds): cold 7 min 38 s for
  304 crates; after clearing only the workspace crates 3 min 9 s for 56 crates; the clear itself 2.7 s; size 14 GB. Today
  the seat directory holds 45 GB, the release directory 41 GB, and 154 GB is free.

## Approach

1. **One rule names a worktree's build directory:** the declared `lane` place, `<project>-worktrees/targets/<name>`, with
   the worktree's directory name. A worktree elsewhere, or one whose name starts with `head-`, gets a short digest of
   its path added. One function in Convention answers the name; every door below asks it.
2. **The cage** binds that directory read-write and names it in `CARGO_TARGET_DIR`: for the workspace of a write seat, and
   for the one granted worktree of a lead. A head with no worktree grant keeps its own head directory. The setting
   `runner.confinement.seatTarget` keeps its name and its meaning (on or off).
3. **The host** sets the same variable, over any inherited value, for a unit's verify and for a tool job in a linked
   worktree. An operator's own `CARGO_TARGET_DIR` cannot bring the fault back there.
4. **The line in a new worktree's `.cargo/config.toml` stays** and names that directory instead of the shared one, so a
   cargo run by hand or by an uncaged worker without the variable is right too.
5. **The gate directory remembers its tree.** Steps of the recorded tree hold a shared lock, so checks may still run side
   by side. A step of another tree waits for an exclusive lock, clears, records its tree, and goes on under a shared
   one, after reading the record again. The clear covers every crate `cargo metadata` lists with a null `source`; when
   that fails the whole directory is cleared, and when that fails too the step is refused by name and never builds. Lock
   and record lie beside the directory, so a whole clear does not remove them. The child processes inherit the lock:
   while anything a dead supervisor started still runs, no other tree gets in.
6. **Cleanup.** A worktree's directory goes when the worktree is gone (as today), when nothing was built in it for
   `cleanup.ttlDays` days, or when the role that owned the worktree ends. `cleanup.seatTargetBudgetGb` (20) caps each one
   by itself, outside the proportional shrink, so many worktrees never shrink the gate's budget. The old shared directory
   is removed once idle for `cleanup.ttlDays` days.

Rejected:

- A directory inside the worktree, the first draft: removal refuses ignored or untracked bytes there, a project that does
  not ignore the path would see its worktree become dirty, and an older release would never clean it up.
- Clearing the seat directory per tree too: workers build at the same time, so one would wait for or clear the other.
- The gate building in the worktree's directory: a confined worker can write there, and agent-confinement spec 9.5 keeps
  worker output out of what the gates trust.
- One gate directory per worktree: about 14 GB each beside the seat's, to save about 3 minutes when the tree changes.
- Cargo's checksum freshness: not stable in 1.99, and it does not stop one build replacing another's binaries mid-test.

| Risk | Level | What proves it |
|---|---|---|
| The gate directory is recorded as clean but holds another tree's crate | high | criterion 4, with a path crate outside the workspace |
| Disk: each active worktree holds about 14 GB or more, capped at 20 GB | high | criterion 5. With 138 to 154 GB free, 5 to 8 filled directories fit before the 20 GB floor is met; then the longest idle lose output and must build again. Up to 48 worktrees here were touched in 5 days, so the floor will be met on busy days |
| The mount is missing or read-only in the cage | high | criteria 1 and 3; the caged lead scene of `supervision_verbs.rs`, which the host runs |
| The first build in a new worktree is cold, about 8 minutes on a loaded machine | medium | criterion 6 measures it; narrow tests build less; `verify.compileCache` stays available |
| A process left behind keeps the gate locked | medium | criterion 4: the wait is bounded and the refusal names the holder |
| A worker started by the old release still uses the old directory | low | that directory is only removed when idle and unused |

impact-analysis: degraded. The tool is present, but its index does not know `seat_target_resource`, `trim_land_target` or
`point_cargo_at_seat_target`; it gives `recipe_command` one caller. Callers were therefore read with `rg`:
`build_directory("seat")` has three outside tests (resolver, provision, `wiring/worktree.rs`), `recipe_command` two,
`targets::list` one, `run_argv` one (`job.rs`).

## Acceptance criteria

1. [core] A write seat and a lead with a worktree get `CARGO_TARGET_DIR` at the directory of their own worktree, bound
   read-write; two worktrees get two directories; no seat gets the gate's or the old shared one. Command:
   `cargo test -p fgos-execution-engine --test all confinement_policy`.
2. [core] With the old shared directory filled first by tree A, the host's verify of a unit and a tool job in tree B
   compile and run only B's crates, also when the caller's environment names the shared directory, and also when A and B
   run at once. Tests with real cargo and small trees show it. Commands: `cargo test -p fgos unit_run_host`,
   `cargo test -p fgos-execution-engine --test all unit_run`.
3. [core] A new worktree's cargo line names its own directory, the worktree stays clean, and it can be removed after a
   build as today. A caged lead can write its build directory and still nothing of `.fgos`. Commands:
   `cargo test -p fgos-checkout`, `cargo test -p fgos --test supervision_verbs`.
4. [core] A gate step for tree B, in the gate directory tree A filled first, compiles only B's crates, path crates outside
   the workspace included; a second step for B compiles nothing again; steps of two trees never build there at once, also
   after a whole clear and after a supervisor died mid-step; checks of one tree still run side by side; a directory that
   cannot be cleared, or stays held past the bound, refuses the step by name. Command:
   `cargo test -p fgos-run-supervisor`.
5. [core] `fgos worktree targets` lists each worktree's directory; it is reaped when its worktree is gone or when idle for
   `cleanup.ttlDays`, trimmed to `cleanup.seatTargetBudgetGb`, and kept while in use. With 30 of them the budgets of
   the other caches do not shrink. The old shared directory is reaped when idle. Command:
   `cargo test -p fgos-distribution --test all targets`.
6. [core] Warm and cold build time and disk use are measured in the shared directory before the change and in two
   worktrees' own directories after it, and written to `reports/`.
7. [core] The census script, run with the variable a seat gets, builds the addon from its own tree when the old shared
   directory holds another tree's crates; the run is recorded in `reports/`.
8. [core][live-proof: supervisor] On an activated release that carries this change, two Rust worker runs of different
   worktrees run at the same time and each log names only crates of its own worktree.

## Non-goals

- A person's or a head's own cargo in one directory for several checkouts: `p-tcoqmfrcsw` and `p-hfsheqt3j7`. That
  includes a lead that runs cargo by hand in a phase worktree; it uses a unit's verify there.
- A total budget over all build directories: `p-xoobrrz2f4`.
- Adopting the compile cache: `p-5bfotvajc3`.
- Letting read-only checkers build: `p-p3k655czmx`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Which build directory belongs to a worktree | convention | at: packages/convention/rust/src/rules.rs; survivor: the declared kind `lane`; retired: the shared `seat` directory as a place anything builds in |
| The bound directory of a write seat and a lead | agent-confinement | at: packages/execution/engine/src/confinement/policy/resolver.rs; same resource, another place |
| The gate directory's record of its tree, its lock and its clear | run-supervisor | at: packages/run-supervisor/rust/src/head_request/build_tree.rs; used only by `recipe_command` |
| Idle reap and own cap of a worktree's directory | packaging-distribution | at: packages/distribution/rust/src/targets.rs; extends `reap` and the trim there |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Each worktree builds in its own directory](phase-01-each-worktree-builds-in-its-own-directory.md) | - | packages/convention/contracts/convention.rules.v1.json, packages/convention/rust/src/rules.rs, packages/convention/rust/src/lib.rs, packages/convention/rust/tests/golden.rs, packages/execution/engine/src/confinement/policy/resolver.rs, packages/execution/engine/tests/confinement_policy.rs, packages/execution/engine/src/unit_run/verify.rs, packages/execution/engine/src/unit_run/job.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/checkout/src/provision.rs, packages/execution/checkout/tests/checkout.rs, packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/unit_run_host/verify.rs, apps/fgos/src/wiring/unit_run_host/tests/mod.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-standard/runner.yaml, core/config-schema/cleanup.schema.yaml, core/config-schema/runner.schema.yaml, packages/host-runtime/contracts/command-manifest.json, packages/session-host/contracts/head-permissions.v1.json | 1 | draft |
| 2 | [The gate directory holds one tree's crates](phase-02-the-gate-directory-holds-one-trees-crates.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/head_request/build_tree.rs, packages/run-supervisor/rust/tests/head_ticket_verb.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json | 1 | draft |
| 3 | [Integrate, measure and record](phase-03-integrate-measure-and-record.md) | 1, 2 | docs/platform/agent-confinement/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/supervision/spec.md, docs/platform/convention/spec.md, changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md, plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory/** | 2 | draft |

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
| Sandbox: a write seat and a lead lose write access to the directory all worktrees share and gain it to the one of their own worktree, `<project>-worktrees/targets/<name>` | the approval question of this plan |
| Narrower than the row's "the census script builds only from the crates of the tree it checks": true in a worker, a lead and the gates; a person's shell with its own shared `CARGO_TARGET_DIR` stays with `p-tcoqmfrcsw` | the approval question of this plan |
| fgOS deletes the build output of a worktree that still exists once nothing was built there for `cleanup.ttlDays` days; today a directory in that place stays as long as its worktree | the approval question of this plan |

### Split

One land in one release, cut by component: the two directories have different owners and share no decision. The way back
is a revert, because build output is the only state touched outside Git.

## Owner questions

Only the approval question (its id is written here once asked).

## Reality check

Reader: two fresh agents that did not write the plan, a reality check and a red team, on the draft landed as ea9d12e721; the recheck of this revision is recorded below.
Worst case: many worktrees are active at once, the disk meets its 20 GB floor, and idle worktrees lose their output and build cold again (about 8 minutes each); or a process left behind holds the gate and the next verify is refused by name after the bound.
Not checked: the caged scenes and every test suite (none was run), macOS and Windows, how long a clear takes on the real 41 GB directory, whether processes really outlive a killed supervisor, and build figures with the ONNX tests included.

| finding | disposition |
|---|---|
| The workspace clear leaves path crates outside the workspace (both readers, reproduced) | accepted: Approach 5, criterion 4 |
| A whole clear removes the locked directory, so the lock no longer protects it | accepted: lock and record lie beside it |
| Build output inside a worktree blocks its removal and can make it dirty | accepted: the directory moved beside the worktrees |
| After a rollback nothing cleans the new directories | accepted: older releases already reap that place |
| A worktree without `.fgos` loses the read-only guard; the bound directory cannot be made again | accepted: nothing is made in `.fgos` any more; its time is refreshed at launch |
| Budgets per worktree shrink the gate's budget | accepted: own cap, outside the proportional shrink, criterion 5 |
| The disk figure was too hopeful | accepted: the risk table |
| An exclusive lock cancels `release.parallelChecks` | accepted: shared for one tree, exclusive to change trees |
| A dead supervisor frees the lock while its build runs | accepted: the children inherit the lock, criterion 4 |
| Tool jobs and uncaged workers were missed | accepted: Approach 3 and 4, criterion 2 |
| Without the cargo line, cargo by hand writes `target` in the worktree | accepted: the line stays, Approach 4 |
| The path alone does not identify a tree | accepted: path, device and inode, phase 2 |
| The clear is refused on a directory without cargo's mark, and can rewrite `Cargo.lock` | accepted: phase 2, step 4 |
| An undefined profile leads to a whole clear | rejected: true and harmless, it costs one cold build |
| Two verify commands select no test | accepted: corrected |
| Files missing from the footprint | accepted: added |
| No warm figure before the change | accepted: criterion 6, phase 3 |
| The impact-analysis posture was stale | accepted: the tool was run; its index misses three of the functions, so it stays degraded |
| The sandbox change had no row in the Authority map | accepted: added |
| `seat-shared` needs a new argument | rejected: that declaration is no longer needed, `seat` stays declared where it is |
| A lead's one variable follows it into other worktrees | deferred: Non-goals, `p-hfsheqt3j7` |

## Risks and rollback

Revert the merge and activate a release without it. Seats then use the shared directory again, and cargo rebuilds what was
removed. The older release reaps a worktree's directory once that worktree is gone. A worktree made in between keeps a
cargo line that names its own directory, which is still right. No source, record or configuration value is changed.
