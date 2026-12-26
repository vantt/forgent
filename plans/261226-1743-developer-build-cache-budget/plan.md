---
contract: plan-v1
title: "The developer build cache named by CARGO_TARGET_DIR is trimmed to a budget like the other kept caches"
status: draft
blockedBy: []
footprint:
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - packages/distribution/rust/src/timer.rs
  - packages/distribution/rust/src/daemon_entry.rs
  - packages/distribution/rust/src/uninstall.rs
  - packages/distribution/rust/tests/daemon_install.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/daemon_verbs.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261226-1743-developer-build-cache-budget.md
  - plans/261226-1743-developer-build-cache-budget/**
base: cb9ef997b09fc4738561dbb21a70863389e53d31
source:
  - plans/discussions/ds-up23eldygk-discover-p-3h3wwbka2r/DISCUSSION.md
  - p-3h3wwbka2r
created: 2026-12-26
---

# The developer build cache named by CARGO_TARGET_DIR is trimmed to a budget

Mode: high-risk (hard gate: it deletes files in a directory outside the project, named by an environment variable). Not
smaller: the wrong directory or a trim that never runs would both look like success.

## Outcome

`CARGO_TARGET_DIR` tells cargo where to put build output. On fg-server it named one cache shared by every interactive
session, which reached 143 GB on 2026-12-12 and was cut to 55 GB by hand. fgOS already trims its own caches (land,
release, seat, head) to a budget, oldest output first and only while idle. After this plan it trims this one the same
way, when a budget is set for it, and the background keeper can see which directory it is.

## Facts found while planning

- **The keeper cannot see the variable today.** The regular trim runs in `fgos keeper run`: its `reap-targets` step runs
  on every keeper run, not only below the disk floor (`apps/fgos/src/wiring/supervision.rs`, `tend_disk`), and ends in
  `trim_land_target` (`apps/fgos/src/wiring/worktree.rs`, `run_targets`). The keeper is started by `fgosd`, whose project
  entry carries only `PATH`, `HOME`, the herdr variables and `XDG_RUNTIME_DIR` (`service_vars` in
  `packages/distribution/rust/src/timer.rs`; the live entry on fg-server2 has exactly these). A confined head has its own
  head directory in the variable. So a budget alone would act only when a person runs `fgos worktree remove` or
  `targets --reap` in their shell. This answers point 3 of the discussion: phase 2 is needed.
- **The shared trim marks what it is given.** `trim_shared_to_budget_and_floor` writes `CACHEDIR.TAG` into each real
  directory. The developer cache must not go through it. `trim_to_budget_and_floor` marks nothing and refuses an
  untagged directory or a symlink: it is reused as it is.
- **Prior art.** ad42b4e146 added the head budget the same way (its file set is the model for phase 1).
  `261222-1831-kept-build-caches-are-marked-and-trimmed` named this cache a non-goal and left it to this row. No earlier
  mechanism for it was removed.
- This plan was written on fg-server2, where neither the variable (in the shell files) nor the cache exists. The 143 GB
  is from fg-server.

## Approach

1. One pure question in `targets.rs`: given the variable's value and the project's main checkout, which directory is the
   developer cache, if any. It answers none for an unset, empty or relative value, and for a directory that is, lies
   inside or contains one fgOS already owns (`<main>/.fgos`, `<project>-worktrees`), compared after links are resolved.
2. `trim_land_target` trims that directory last, with its own budget, through `trim_to_budget_and_floor`; what the other
   trims freed counts first toward the floor. Its budget joins the proportional fit (`effective_budgets`).
3. The project's `fgosd` entry carries `CARGO_TARGET_DIR`, taken from the shell that runs `fgos doctor --fix`, judged by
   the same question.

Rejected:

- Pointing the variable at a cache already trimmed: closed by D1.
- A config key holding the path: D2 says the environment of the trimming process.
- Trimming at the end of each test run, where the variable is present: a new trigger in another pack, and it misses
  plain `cargo` builds.
- A doctor row for the size (D3 allows at most one): it would walk tens of GB of files on each `fgos doctor`. The
  existing row `machine-daemon` already warns when the entry lacks a variable the caller has, and the trim's answer and
  the keeper's `over-budget-kept` event name a cache left over budget.

| Risk | Level | What proves it |
|---|---|---|
| Deleting in a directory that is not a cargo cache | high | criterion 2: never marked, needs both `CACHEDIR.TAG` and `.rustc_info.json`; only entries of a profile's four output directories (`TRIMMED_PROFILE_DIRS`) are ever removed |
| Trimming a fgOS cache twice, or a head's cache under the wrong budget | medium | criterion 3 |
| The trim never runs because the keeper lacks the variable | high | criteria 4 and 6 |
| A build starts while a large trim runs and loses an output | medium | same rule as the other caches: judged idle first; the build fails or rebuilds and a rerun repairs it. The first trim is the long one |
| Jobs the keeper starts inherit the variable | medium | release checks and confined heads and seats set their own value; the Git addon rebuild of the main checkout uses the developer cache, as in the person's own shell |

impact-analysis: full by `fgos dispatch decide`; the callers were read with `rg`: `trim_land_target` has three
(`run_targets`, the remove path, `sweep_targets`), `list` one outside tests, `service_vars` one outside tests.

## Acceptance criteria

1. [core] With `cleanup.developerTargetBudgetGb` set, the directory `CARGO_TARGET_DIR` names in the trimming process is
   trimmed by `fgos worktree targets --reap`, a delivered `worktree remove` and the keeper, oldest outputs first, to its
   budget and for the free-disk floor, and kept whole while a process uses it. `worktree targets` lists it as kind
   `developer`, and `--reap` never removes it whole. Command: `cargo test -p fgos-distribution --test targets`.
2. [core] fgOS never writes into that directory and removes nothing from it unless it is a real directory holding
   `CACHEDIR.TAG` and `.rustc_info.json`, both of which cargo writes. With the key 0 (the shipped default) it is never
   touched, also below the floor. Same command, plus one wiring case in `apps/fgos/tests/supervision_verbs.rs`.
3. [core] An unset, empty or relative value, and a directory that overlaps one fgOS already owns, give no developer
   cache, also when reached through a link. Same command as 1.
4. [core] The project's `fgosd` entry carries `CARGO_TARGET_DIR` of the caller when it names a developer cache by 3 and
   the value is safe to store. An installed value stays while its directory exists; a caller without the variable never
   drops it; a head's or release check's own value is never stored. A value that cannot be stored is left out and never
   makes the entry fail. Command: `cargo test -p fgos-distribution daemon_entry`.
5. [core] The key is in `core/config-standard` and `core/config-schema`; `cargo test -p fgos-config` is green.
6. [core][live-proof: secretary] On fg-server, on a release that carries this change and with the budget at 60, a day of
   normal work keeps the cache under its budget; sizes before and after are recorded. Steps:
   [phase 3](phase-03-integrate-and-record.md#live-proof).

## Non-goals

- Judging free disk on the disk that holds each cache: `p-4rx4bdlmka`. Until then the floor reads the main checkout's disk.
- Trimming on Windows: the entry carries the variable there, but without a process list every cache counts as in use, as today.
- Changing how the other caches are trimmed, or the in-use check.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Which directory is the developer cache; kind `developer` in the target listing | packaging-distribution | at: packages/distribution/rust/src/targets.rs; extends `list`, `reap` and the trim there |
| The developer cache in the project's trim answer | host-surface | at: apps/fgos/src/wiring/worktree.rs; same function, no new door |
| `CARGO_TARGET_DIR` in a project's `fgosd` entry | packaging-distribution | at: packages/distribution/rust/src/daemon_entry.rs; contract `fgosd/machine-files.v1` is unchanged (`env` is an open map) |
| Key `cleanup.developerTargetBudgetGb` | config | beside the four budgets in `cleanup` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Trim the developer cache](phase-01-trim-the-developer-cache.md) | - | packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json | 1 | draft |
| 2 | [The keeper sees the variable](phase-02-the-keeper-sees-the-variable.md) | 1 | packages/distribution/rust/src/timer.rs, packages/distribution/rust/src/daemon_entry.rs, packages/distribution/rust/src/uninstall.rs, packages/distribution/rust/tests/daemon_install.rs, apps/fgos/src/wiring/uninstall.rs, apps/fgos/tests/daemon_verbs.rs | 2 | draft |
| 3 | [Integrate and record](phase-03-integrate-and-record.md) | 1, 2 | docs/platform/packaging-distribution/spec.md, changelog.d/261226-1743-developer-build-cache-budget.md, plans/261226-1743-developer-build-cache-budget/** | 3 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| after a release with this change is active on fg-server: set this project's budget | fgos config patch plans/261226-1743-developer-build-cache-budget/developer-budget.patch.yaml --reason "trim the developer build cache to 60 GiB" | supervisor |

The second step belongs to the live proof and does not hold the plan: a release without this change does not know the key.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| fgOS may delete old build output in a directory outside the project, the one `CARGO_TARGET_DIR` names. Off by default for every project; this project sets 60 GiB | the approval question of this plan |
| One command by the owner in their own terminal on fg-server after that release, `fgos doctor --fix --only machine-daemon`, because only that shell has the variable. Without it the trim runs only when a person runs a fgOS cleanup command there | the approval question of this plan |

### Split

One change in one land: phases follow the code (the rule, then its second user), and nothing on disk changes until a
budget is set, so the way back is a revert.

## Owner questions

Only the approval question (its id is written here once asked).

## Reality check

Pending: a fresh reader and a red team read the landed draft.

## Risks and rollback

Revert the merge. The key is then unknown, so unset it first with `fgos config unset cleanup.developerTargetBudgetGb`. An
entry that carries the variable is rewritten without it by the next `fgos doctor --fix`. Deleted build output is rebuilt
by cargo; nothing else is removed. To stop the trim at once, set the key to 0.
