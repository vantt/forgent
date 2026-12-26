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
  - apps/fgos/src/wiring/supervision/addon.rs
  - apps/fgos/src/wiring/doctor/daemon.rs
  - apps/fgos/src/wiring/doctor/mailbox.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/daemon_verbs.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/supervision/spec.md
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
  above the disk floor too, when the project has a linked worktree (`apps/fgos/src/wiring/supervision.rs`, `tend_disk`),
  and ends in `trim_land_target` (`apps/fgos/src/wiring/worktree.rs`, `run_targets`). The keeper is started by `fgosd`, whose project
  entry carries only `PATH`, `HOME`, the herdr variables and `XDG_RUNTIME_DIR` (`service_vars` in
  `packages/distribution/rust/src/timer.rs`; the live entry on fg-server2 has exactly these). A confined head has its own
  head directory in the variable. So a budget alone would act only when a person runs `fgos worktree remove` or
  `targets --reap` in their shell. This answers point 3 of the discussion: phase 2 is needed.
- **The shared trim marks what it is given.** `trim_shared_to_budget_and_floor` writes `CACHEDIR.TAG` into each real
  directory. The developer cache must not go through it. `trim_to_budget_and_floor` marks nothing and refuses an
  untagged directory or a symlink: it is reused as it is.
- **Above the floor a failed trim is silent.** `reap-targets` drops the trim's answer; only `sweep_targets`, below the
  floor, raises an event. A cache that is never idle or never trimmable would grow unseen, as on 2026-12-12.
- **Prior art.** ad42b4e146 added the head budget the same way (its file set is the model for phase 1).
  `261222-1831-kept-build-caches-are-marked-and-trimmed` named this cache a non-goal and left it to this row. No earlier
  mechanism for it was removed.
- This plan was written on fg-server2, where neither the variable (in the shell files) nor the cache exists. The 143 GB
  is from fg-server.

## Approach

1. One pure question in `targets.rs`: given the variable's value and the project's main checkout, which directory is the
   developer cache, if any. It answers none for an unset, empty or relative value, and for a directory fgOS owns in
   any project: a path with a `.fgos` part or a `*-worktrees` part, one inside a linked worktree (an ancestor whose
   `.git` is a file), or one that contains `<main>/.fgos` or `<project>-worktrees`. Links are resolved first, also for a
   value with a trailing slash.
2. `trim_land_target` trims that directory last, with its own budget, through `trim_to_budget_and_floor`, after it let go
   of the merge slot and also when the slot was busy: no land builds there, so no land waits for it. Free disk is read
   again for it. Its budget joins the proportional fit (`effective_budgets`), unless it lies on another disk than the
   main checkout: then the floor does not apply to it either.
3. A trim asks again whether the cache is in use after every 5 GiB it removed, and stops if it is. An entry that is
   already gone counts as removed, so two projects that trim one directory do not fail each other.
4. The regular keeper run reports on this cache: one event a day when it is over budget and not trimmable or the trim
   failed, or when it is in use and at least twice its budget (busy just over budget is a normal working day; the 143 GB
   of 2026-12-12 against 60 would have raised). A project with no linked worktree is trimmed too.
5. While the budget is above 0, the project's `fgosd` entry carries `CARGO_TARGET_DIR` from the shell that last ran
   `fgos doctor --fix` with a value that names an existing cargo cache by 1. A shell without such a value changes nothing.
   With the budget at 0 the variable is not carried. The keeper starts its Git addon rebuild without the variable, so it
   goes where it goes today and the trim cannot cut it.

Rejected:

- Pointing the variable at a cache already trimmed: closed by D1.
- A config key holding the path: D2 says the environment of the trimming process.
- Trimming at the end of each test run, where the variable is present: a new trigger in another pack, and it misses
  plain `cargo` builds.
- A doctor row for the size (D3 allows at most one): it would walk tens of GB of files on each `fgos doctor`. The
  existing row `machine-daemon` fails when the entry lacks the value the caller has or holds another, and the keeper's
  event (4) names a cache that stays over budget.
- Trimming more than the four output directories of a profile: on the one cache that was measured, `deps` and
  `incremental` held 137 of 143 GB. If the rest alone ever exceeds the budget, the event of 4 names it.

| Risk | Level | What proves it |
|---|---|---|
| Deleting in a directory that is not a cargo cache | high | criterion 2: never marked, needs both `CACHEDIR.TAG` and `.rustc_info.json`; only entries of a profile's four output directories (`TRIMMED_PROFILE_DIRS`) are ever removed |
| Trimming a cache fgOS owns, here or in another project, under the wrong budget | medium | criterion 3 |
| The trim never runs because the keeper lacks the variable | high | criteria 4, 5 and 7 |
| A build starts while a large trim runs and loses an output | medium | criterion 1: asked again every 5 GiB. A build that starts in between may fail once; a rerun repairs it |
| Jobs the keeper starts inherit the variable | medium | the addon rebuild drops it (criterion 4); release checks and confined heads and seats set their own. An unconfined agent uses the developer cache, as in the person's own shell |
| The new budget shrinks the others when all exceed the disk | medium | only when the key is set. On fg-server2 (457 GiB, 21 head directories) the fit would go from 0.96 to 0.85, so land and release to about 51 GiB; those caches then lose older output sooner |

impact-analysis: full by `fgos dispatch decide`; the callers were read with `rg`: `trim_land_target` has three
(`run_targets`, the remove path, `sweep_targets`), `list` one outside tests, `service_vars` one outside tests.

## Acceptance criteria

1. [core] With `cleanup.developerTargetBudgetGb` set, the directory `CARGO_TARGET_DIR` names in the trimming process is
   trimmed by `fgos worktree targets --reap`, a delivered `worktree remove` and the keeper, oldest outputs first, to its
   budget and for the free-disk floor. It is kept whole while a process uses it, and a trim stops when a process starts
   to. Two trims of one directory at once do not fail. `worktree targets` lists it as kind `developer`, and `--reap`
   never removes it whole. The trim holds no merge slot. Command: `cargo test -p fgos-distribution --test targets`.
2. [core] fgOS never writes into that directory and removes nothing from it unless it is a real directory holding
   `CACHEDIR.TAG` and `.rustc_info.json`, both of which cargo writes. With the key 0 (the shipped default) it is never
   touched, also below the floor. Same command, plus one wiring case in `apps/fgos/tests/supervision_verbs.rs`.
3. [core] An unset, empty or relative value, and a directory fgOS owns in this or another project or that lies in a
   linked worktree, give no developer cache, also when reached through a link. Same command as 1.
4. [core] With the budget above 0, the project's `fgosd` entry carries the caller's `CARGO_TARGET_DIR` when it names an
   existing cargo cache by 2 and 3, in place of an older value; a caller without one keeps the older value; a head's or
   release check's own directory is never stored; a value that cannot be stored is left out and never makes the entry
   fail. With the budget at 0 the entry does not carry it. The keeper's addon rebuild starts without it. Commands:
   `cargo test -p fgos-distribution daemon_entry`, `cargo test -p fgos addon`.
5. [core] Above the disk floor too, the keeper raises at most one event a day that names this cache, in the cases of
   Approach 4 and in no other. Command: `cargo test -p fgos over_budget`.
6. [core] The key is in `core/config-standard` and `core/config-schema`; `cargo test -p fgos-config` is green.
7. [core][live-proof: secretary] On fg-server, on a release that carries this change and with the budget at 60, a day of
   normal work keeps the cache under its budget; sizes before and after are recorded. Steps:
   [phase 3](phase-03-integrate-and-record.md#live-proof).

## Non-goals

- Judging free disk on the disk that holds each cache: `p-4rx4bdlmka`. Until then the floor reads the main checkout's disk.
- Trimming on Windows: the entry carries the variable there, but without a process list every cache counts as in use, as today.
- Changing when the other caches are trimmed, their order, or what counts as in use. They gain only Approach 3, since the
  trim is shared.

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
| 1 | [Trim the developer cache](phase-01-trim-the-developer-cache.md) | - | packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/supervision/addon.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json | 1 | draft |
| 2 | [The keeper sees the variable](phase-02-the-keeper-sees-the-variable.md) | 1 | packages/distribution/rust/src/timer.rs, packages/distribution/rust/src/daemon_entry.rs, packages/distribution/rust/src/uninstall.rs, packages/distribution/rust/tests/daemon_install.rs, apps/fgos/src/wiring/uninstall.rs, apps/fgos/src/wiring/doctor/daemon.rs, apps/fgos/src/wiring/doctor/mailbox.rs, apps/fgos/tests/daemon_verbs.rs | 2 | draft |
| 3 | [Integrate and record](phase-03-integrate-and-record.md) | 1, 2 | docs/platform/packaging-distribution/spec.md, docs/platform/supervision/spec.md, changelog.d/261226-1743-developer-build-cache-budget.md, plans/261226-1743-developer-build-cache-budget/** | 3 | draft |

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
| Narrower than the row's "is trimmed": a directory without the two files cargo writes (`CACHEDIR.TAG`, `.rustc_info.json`) is left alone and named in an event | the approval question of this plan |
| Narrower than the row's "keeps it under its budget": the cache may be over budget while a process uses it, and is trimmed at the first idle keeper run | the approval question of this plan |

### Split

One change in one land: phases follow the code (the rule, then its second user), and nothing on disk changes until a
budget is set, so the way back is a revert.

## Owner questions

Only the approval question (its id is written here once asked).

## Reality check

Reader: two fresh agents that did not write the plan, a reality check and a red team, on the draft landed as dd7dd6613b.
Worst case: the variable names a cache that another project or worktree owns and it is trimmed under the wrong budget, which costs rebuilds; or the cache is never idle when the keeper runs and grows, now named once a day from twice its budget. No source or data is at risk: only four output directories of a marked cargo cache are ever cut.
Not checked: fg-server itself (whether the variable is still set, the cache's size and marks, how often it is idle), how long the first trim takes, the environment of unconfined agents, macOS and Windows; no test was run.

| finding | disposition |
|---|---|
| Two more files construct `Host` (`doctor/daemon.rs`, `doctor/mailbox.rs`) | accepted: in the footprint and phase 2 |
| Above the disk floor a cache left over budget is silent | accepted: Approach 4, criterion 5 |
| The keeper's own addon rebuild could be cut by the trim and is not retried | accepted: it starts without the variable, criterion 4 |
| Ownership was judged for this project only, and not for worktrees elsewhere | accepted: Approach 1, criterion 3 |
| A wrong or old stored value could not be corrected, or could flap | accepted: the last shell that names an existing cache wins, Approach 5 |
| The variable reached the entry with the budget at 0, and undo left it there | accepted: carried only with a budget above 0 |
| Two projects trimming one directory fail each other | accepted: Approach 3 |
| The first large trim holds the merge slot, and a build may start during it | accepted: no slot, and in use is asked again every 5 GiB |
| A cache on another disk is cut for no gain | accepted: no floor and no fit for it, Approach 2 |
| A link with a trailing slash passes as a directory | accepted: resolved first, with a test in phase 1 |
| The new budget shrinks the others | accepted: stated under the risks, with the figures |
| Output outside the four directories could empty the warm part each run | rejected: 6 of 143 GB on the measured cache; see Rejected |
| The supervision spec lists the caches that raise the event | accepted: in phase 3 |
| "every keeper run" and the unset step of the rollback were inexact | accepted: both corrected |
| Two criteria narrow the row's words | accepted: both under Beyond the rule |
| Authority rows not proven by one `locate` query | rejected: the row ids exist in the model and `fgos coding plan check` judged each `at:` placement |

## Risks and rollback

To stop the trim at once, set the key to 0 with `fgos config patch` (the supervisor may); the next `fgos doctor --fix`
then drops the variable from the entry. To undo the change, unset the key the same way first, since the older code does
not know it, then revert the merge. Deleted build output is rebuilt by cargo; nothing else is removed.
