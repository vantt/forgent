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
  - packages/execution/checkout/src/create.rs
  - packages/execution/checkout/tests/checkout.rs
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - apps/fgos/src/wiring/unit_run_host/tests/mod.rs
  - core/config-standard/runner.yaml
  - core/config-schema/runner.schema.yaml
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - packages/host-runtime/contracts/command-manifest.json
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_ticket_verb.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - docs/platform/agent-confinement/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/convention/spec.md
  - docs/platform/session-host/spec.md
  - changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md
  - plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory/**
base: 2f5cf3508791528fa58a33d8f5b6f4b1f17de151
source:
  - p-7uqio5zlge
  - p-7eksvudkbk
created: 2026-12-29
---

# A check compiles only the crates of the tree it checks

Mode: high-risk (hard gates: it changes a sandbox mount, and it deletes build output). Not smaller: a wrong mount breaks
every worker that writes, and one place left shared keeps the fault without a sign.

## Outcome

Cargo decides by file time whether a crate is already built, and it names a workspace crate the same in every worktree.
When two worktrees share one build directory, a check can therefore compile against the other tree's crate. It then
fails on code the branch does not have, or passes although the branch's own code is wrong. After this plan:

- a worker, a lead and the host's verify of a unit each build in a directory that belongs to the worktree they check;
- the pre-land verify of a worktree builds in a second directory of that worktree, which no confined agent can write;
- release checks keep the directory they have, used by nothing else, which is safe with one gate seat (the default);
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
- **Cost, measured 2026-12-29 on fg-server2** (24 threads, load about 50, `cargo build --workspace --bins --lib --tests`;
  49 targets that link the ONNX library failed to link and are left out, so these are lower bounds): cold 7 min 38 s for
  304 crates; after clearing only the workspace crates 3 min 9 s for 56 crates; the clear itself 2.7 s; size 14 GB. Today
  the seat directory holds 45 GB, the release directory 41 GB, and 154 GB is free.

## Approach

1. **One rule names a worktree's build directories**, both of the declared kind `lane`, under
   `<project>-worktrees/targets/`: `<name>` for its workers and `gate-<name>` for its pre-land verify, with the worktree's
   directory name. A worktree elsewhere, or one whose name starts with `head-` or `gate-`, gets a short digest of its path
   in front, so no worktree can name a head's or a gate's directory. One function in Convention answers both names.
2. **The cage** binds `<name>` read-write and names it in `CARGO_TARGET_DIR`: for the workspace of a write seat, and for
   the one granted worktree of a lead. A head with no worktree grant keeps its own head directory. No cage ever gets a
   `gate-` directory, and the door that creates worktrees refuses a path under `targets/`. The setting `runner.confinement.seatTarget` keeps its name and its meaning (on or off).
3. **The host** sets `<name>`, over any inherited value, for a unit's verify and for a tool job in a linked worktree. An
   operator's own `CARGO_TARGET_DIR` cannot bring the fault back there.
4. **The line in a new worktree's `.cargo/config.toml` stays** and names `<name>` instead of the shared directory, so a
   cargo run by hand or by an uncaged worker without the variable is right too.
5. **The ticketed pre-land verify** builds in `gate-<name>`. Release checks and the release's stage keep the shared gate
   directory: each works in a checkout made after it took the gate seat, so with one seat, the default, every file is newer
   than any artifact. The verify was the only one there that did not, and it joined with e780058db4. More than one seat
   (`release.gate.ceiling`) is unsafe today and stays so: `p-bipmnlr7uh`.
6. **Cleanup.** Both directories go when the worktree is gone (as today), when nothing was built in them for
   `cleanup.ttlDays` days, or when the role that owned the worktree ends. `cleanup.seatTargetBudgetGb` (20) caps each one
   by itself, outside the proportional shrink, so many worktrees never shrink the release checks' budget. The old shared
   directory is removed once idle for `cleanup.ttlDays` days.

Rejected:

- One gate directory cleared whenever the tree changes, the second draft: it needs a lock, a record and a clear, and each
  had a hole (crates outside the workspace, processes that outlive the lock, projects with no root `Cargo.toml`). It
  saved disk, not risk.
- A directory inside the worktree, the first draft: removal refuses ignored or untracked bytes there, a project that does
  not ignore the path would see its worktree become dirty, and an older release would never clean it up.
- The verify building in `<name>`: a confined worker can write there, and agent-confinement spec 9.5 keeps worker output
  out of what the gates trust.
- Cargo's checksum freshness: not stable in 1.99, and it does not stop one build replacing another's binaries mid-test.

| Risk | Level | What proves it |
|---|---|---|
| A confined agent can write what the verify trusts | high | criteria 1 and 4: the name rule and the mounts |
| Disk: about 14 GB or more, at most 20 GB, for each worktree that builds, and as much again for one that is verified | high | criterion 5. With 138 to 154 GB free, 5 to 8 filled directories fit before the 20 GB floor is met; then the longest idle lose output and must build again. Up to 48 worktrees here were touched in 5 days, so the floor will be met on busy days |
| The mount is missing or read-only in the cage | high | criteria 1 and 3; the caged lead scene of `supervision_verbs.rs`, which the host runs |
| The first build in a new directory is cold, about 8 minutes on a loaded machine: once for a worktree's workers, once for its verify | medium | criterion 6 measures it; later runs are warm; `verify.compileCache` stays available |
| The nightly suite's directory (29 GB) is a `lane` too and is cut to 20 GB | low | accepted: the oldest output goes first, and the run is at night |
| A worker started by the old release still uses the old directory | low | that directory is only removed when idle and unused |

impact-analysis: degraded. The tool is present, but its index does not know `seat_target_resource`, `trim_land_target` or
`point_cargo_at_seat_target`; it gives `recipe_command` one caller. Callers were therefore read with `rg`:
`build_directory("seat")` has three outside tests (resolver, provision, `wiring/worktree.rs`), `recipe_command` two,
`targets::list` one, `run_argv` one (`job.rs`).

## Acceptance criteria

1. [core] A write seat and a lead with a worktree get `CARGO_TARGET_DIR` at the directory of their own worktree, bound
   read-write; two worktrees get two directories; no seat, whatever its worktree is called, gets a `gate-` or `head-`
   directory or an old shared one, and no worktree can be created under `targets/`. Commands: `cargo test -p fgos-convention`,
   `cargo test -p fgos-checkout`,
   `cargo test -p fgos-execution-engine --test all confinement_policy`.
2. [core] With the old shared directory filled first by tree A, the host's verify of a unit and a tool job in tree B
   compile and run only B's crates, also when the caller's environment names the shared directory, and also when A and B
   run at once. Tests with real cargo and small trees show it. Commands: `cargo test -p fgos unit_run_host`,
   `cargo test -p fgos-execution-engine --test unit_run`.
3. [core] A new worktree's cargo line names its own directory, the worktree stays clean, and it can be removed after a
   build as today. A caged lead can write its build directory and still nothing of `.fgos`. Commands:
   `cargo test -p fgos-checkout`, `cargo test -p fgos --test supervision_verbs`.
4. [core] A ticketed verify of worktree B builds in B's `gate-` directory and compiles only B's crates, path crates outside
   the workspace included, when the release checks' directory and B's own worker directory were filled by tree A first; a
   second verify of B compiles nothing again. Release checks and stage use the directory they use today. A project
   without Cargo is verified as today. Command: `cargo test -p fgos-run-supervisor`.
5. [core] `fgos worktree targets` lists each worktree's directories; they are reaped when the worktree is gone or when idle for
   `cleanup.ttlDays`, trimmed to `cleanup.seatTargetBudgetGb`, and kept while in use. An unused one goes without cargo. With 30 of them the budgets of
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
- Two release gates at once: `p-bipmnlr7uh`.
- A total budget over all build directories: `p-xoobrrz2f4`.
- Adopting the compile cache: `p-5bfotvajc3`.
- Letting read-only checkers build: `p-p3k655czmx`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Which build directory belongs to a worktree | convention | at: packages/convention/rust/src/rules.rs; survivor: the declared kind `lane`; retired: the shared `seat` directory as a place anything builds in |
| The bound directory of a write seat and a lead | agent-confinement | at: packages/execution/engine/src/confinement/policy/resolver.rs; same resource, another place |
| The ticketed verify's build directory | run-supervisor | at: packages/run-supervisor/rust/src/head_request.rs; survivor: `recipe_command`; retired: its use of the release checks' directory for a verify |
| Idle reap and own cap of a worktree's directory | packaging-distribution | at: packages/distribution/rust/src/targets.rs; extends `reap` and the trim there |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Each worktree builds in its own directory](phase-01-each-worktree-builds-in-its-own-directory.md) | - | packages/convention/contracts/convention.rules.v1.json, packages/convention/rust/src/rules.rs, packages/convention/rust/src/lib.rs, packages/convention/rust/tests/golden.rs, packages/execution/engine/src/confinement/policy/resolver.rs, packages/execution/engine/tests/confinement_policy.rs, packages/execution/engine/src/unit_run/verify.rs, packages/execution/engine/src/unit_run/job.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/checkout/src/provision.rs, packages/execution/checkout/src/create.rs, packages/execution/checkout/tests/checkout.rs, apps/fgos/src/wiring/unit_run_host/verify.rs, apps/fgos/src/wiring/unit_run_host/tests/mod.rs, core/config-standard/runner.yaml, core/config-schema/runner.schema.yaml, packages/session-host/contracts/head-permissions.v1.json, apps/fgos/tests/supervision_verbs.rs | 1 | draft |
| 2 | [Clean up each worktree's directories](phase-02-clean-up-each-worktrees-directories.md) | 1 | packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml, packages/host-runtime/contracts/command-manifest.json | 2 | draft |
| 3 | [The pre-land verify builds in its own directory](phase-03-the-pre-land-verify-builds-in-its-own-directory.md) | 1 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_ticket_verb.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json | 2 | draft |
| 4 | [Integrate, measure and record](phase-04-integrate-measure-and-record.md) | 2, 3 | docs/platform/agent-confinement/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/supervision/spec.md, docs/platform/convention/spec.md, docs/platform/session-host/spec.md, changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md, plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory/** | 3 | draft |

Until this plan's release is active, the fault it fixes can hit its own phases, also when they build one after the other.
Each phase therefore builds in `target` inside its own worktree, which this repository ignores: the lead names that
`CARGO_TARGET_DIR` in every worker brief and inside every unit's `--verify` command. For the pre-land verify the lead makes
a new worktree at the commit just before it.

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
| Sandbox: a write seat and a lead lose write access to the directory all worktrees share and gain it to one of their own worktree, `<project>-worktrees/targets/<name>` | the approval question of this plan |
| Narrower than the row's "the census script builds only from the crates of the tree it checks": true in a worker, a lead in its plan worktree and the gates; a person's shell with its own shared `CARGO_TARGET_DIR` stays with `p-tcoqmfrcsw` | the approval question of this plan |
| fgOS deletes the build output of a worktree that still exists once nothing was built there for `cleanup.ttlDays` days; today a directory in that place stays as long as its worktree | the approval question of this plan |

### Split

One land in one release, cut by component: the name rule comes first, then its cleanup and its second user. The way back
is a revert, because build output is the only state touched outside Git.

## Owner questions

Only the approval question (its id is written here once asked).

## Reality check

Reader: two fresh agents that did not write the plan, a reality check and a red team, on the draft landed as ea9d12e721; both rechecked the second draft (c423fcc37e), and the red team read the third (15166dd919); their points are in the table.
Worst case: many worktrees are active at once, the disk meets its 20 GB floor, and idle worktrees lose their output and build cold again, about 8 minutes each and more with the ONNX tests.
Not checked: the caged scenes and every test suite (none was run), macOS and Windows, build figures with the ONNX tests included, and the last corrections (the rows marked third draft), which no reader read again.

| finding | disposition |
|---|---|
| The workspace clear leaves path crates outside the workspace (both readers, reproduced) | accepted: nothing is cleared between trees any more, criterion 4 |
| A whole clear removes the locked directory, so the lock no longer protects it | accepted: the lock is gone with the clear |
| Build output inside a worktree blocks its removal and can make it dirty | accepted: the directory moved beside the worktrees |
| After a rollback nothing cleans the new directories | accepted: older releases already reap that place |
| A worktree without `.fgos` loses the read-only guard; the bound directory cannot be made again | accepted: nothing is made in `.fgos` any more; its time is refreshed at launch |
| Budgets per worktree shrink the gate's budget | accepted: own cap, outside the proportional shrink, criterion 5 |
| The disk figure was too hopeful | accepted: the risk table |
| An exclusive lock cancels `release.parallelChecks` | accepted: no lock, release checks run as today |
| A dead supervisor frees the lock while its build runs | accepted: no lock; what is left running builds only in its own tree's directory |
| Tool jobs and uncaged workers were missed | accepted: Approach 3 and 4, criterion 2 |
| Without the cargo line, cargo by hand writes `target` in the worktree | accepted: the line stays, Approach 4 |
| The path alone does not identify a tree | accepted: no record of the tree is kept; a tree moved to the name of another is not covered, since no fgOS door moves one |
| The clear is refused on a directory without cargo's mark, and can rewrite `Cargo.lock` | accepted: nothing is cleared before a check |
| An undefined profile leads to a whole clear | rejected: there is no such clear any more |
| Two verify commands select no test | accepted: corrected |
| Files missing from the footprint | accepted: added |
| No warm figure before the change | accepted: criterion 6, phase 4 |
| The impact-analysis posture was stale | accepted: the tool was run; its index misses three of the functions, so it stays degraded |
| The sandbox change had no row in the Authority map | accepted: added |
| `seat-shared` needs a new argument | rejected: that declaration is no longer needed, `seat` stays declared where it is |
| Second draft: the clear refuses every gate step in a project without a root `Cargo.toml` | accepted: no clear; an unused directory is removed without cargo, phase 2 |
| Second draft: the lock is not held below Node, can leak, has no bound, and parallel checks still queue | accepted: the design was replaced, see Rejected |
| Second draft: the `unit_run` command misses its file | accepted: corrected |
| Second draft: a digest after a `head-` name does not help | accepted: it goes in front, criterion 1 |
| Second draft: a directory waits for the idle age while a worktree with a similar name exists | rejected: true today as well, and it only delays the removal |
| Second draft: the nightly suite's directory is cut too | accepted: named as a cost in the risk table |
| Second draft: the measuring steps do not say where they run; a spec is missing; phase 1 is too large | accepted: phase 4 says where, the spec is added, phase 1 is split |
| Third draft: phase 1 was red by its own design | accepted: it now owns the one expectation it changes |
| Third draft: building one after the other does not protect the plan's own phases | accepted: each phase builds inside its own worktree until the release is active |
| Third draft: a lead could create a worktree at a `gate-` path | accepted: refused at the creating door, criterion 1; the verify and the reap refuse a directory that holds `.git` |
| Third draft: the cleanup wording could remove a live worker's empty directory or unmarked scratch | accepted: phase 2, steps 1, 3 and 4 |
| Third draft: release checks are safe only with one gate seat | accepted: said in Approach 5; the rest is `p-bipmnlr7uh` |
| A lead's one variable follows it into other worktrees | deferred: Non-goals, `p-hfsheqt3j7` |

## Risks and rollback

Revert the merge and activate a release without it. Seats then use the shared directory again, and cargo rebuilds what was
removed. The older release reaps a worktree's directory once that worktree is gone. A worktree made in between keeps a
cargo line that names its own directory, which is still right. No source, record or configuration value is changed.
