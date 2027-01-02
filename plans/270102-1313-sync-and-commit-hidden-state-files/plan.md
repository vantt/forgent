---
contract: plan-v1
title: "A sync takes the trunk's version of a hidden .fgos file, and a unit's commit includes the one it declared"
status: ready
blockedBy: []
base: f27caff797cc52a41f3f077461285ff8e89b4bd3
footprint:
  - packages/git/rust/src/sync.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/execution/engine/src/unit_run/git_port.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - apps/fgos/src/wiring/branch_refresh.rs
  - apps/fgos/tests/session_write_publish.rs
  - docs/platform/git/spec.md
  - docs/platform/agent-context-engine/spec.md
  - changelog.d/270102-1313-sync-and-commit-hidden-state-files.md
  - plans/270102-1313-sync-and-commit-hidden-state-files/**
source:
  - plans/discussions/ds-so2h4lo3zf-discover-p-e3arjew7jh/DISCUSSION.md
  - p-e3arjew7jh
created: 2027-01-02
---

# A sync and a unit's commit handle the .fgos files a worktree hides

Mode: high-risk. Flags: data loss (hard gate: a sync overwrites local bytes), existing covered behavior, public contracts (the Git component's
Sync and ScopedCommit). A smaller lane would skip the second reader, and this change deletes bytes and touches the index.

`fgos worktree create` marks every tracked `.fgos/` file of a linked worktree with Git's skip-worktree flag ("hidden" below) and removes it from
disk. Generators and merges write some of them back.

## Outcome

- Refreshing a linked worktree from the trunk no longer stops because a hidden `.fgos/` file was changed locally: the worktree gets the trunk's
  version, with no command from the owner.
- A `.fgos/` file that a run declares by its exact name and rewrites is in its commit, instead of silently missing, and the run still counts as a pass.
- Neither operation loses the hidden flag, and a sync says which local content it replaced and how to get it back.

## Facts found while planning

Measured 2027-01-02 with Git 2.53.0 (the version floor in `packages/git/contracts/git-floor.v1.json`) in scratch repositories, and read at `base`.

1. **The discussion's picture of `sync.rs` is older than the code.** `a0fcdddafc` (2026-12-27) added `refresh_hidden_paths`, which runs before the
   merge and lets through a hidden file rewritten with the same bytes. Its own comment says a file whose bytes differ is still refused.
2. What `git merge` does with a hidden file the trunk changed:

   | local file | result today |
   |---|---|
   | absent | merges; Git writes the trunk's version to disk; the flag stays |
   | bytes differ | refused: "Your local changes ... would be overwritten by merge" |
   | bytes differ, trunk deleted the file | refused the same way |
   | bytes differ, branch also changed it | refused the same way |

   So the "deleted locally" half of the row already works; "modified locally" is the defect.
3. `git restore --ignore-skip-worktree-bits --worktree <path>` puts the index bytes back on a hidden file and **keeps the flag**; every refused case
   above then merges, or reaches the conflict that the store rule already settles. Without that option `git restore` exits 1 on a hidden path.
   The same command also replaces a local **directory** at that path, with its content, and a symbolic link.
4. **The flag is lost today** when a store path is restored with `restore --source=HEAD --staged --worktree`: after the merge for a path both sides
   changed (`start_sync_inner`), and for every restored path in `abort_sync_scoped`.
5. **The commit half.** `scoped_commit` takes a literally declared store file since `d9a8e9cf90`, but it finds changes with `git diff`, which never
   lists a hidden file. Plain `git add` refuses a hidden path. `git add --sparse -A` **exits 0 and stages nothing**. Clearing the flag, adding and
   marking again works, and both the commit and `git reset` then keep the flag.
6. `.githooks/pre-commit` refuses `.fgos/` changes only on `fgw/*` branches, and `.fgos/` deletions everywhere. Plan and phase branches are not `fgw/*`.
7. Seen live: in worktree `270101-2325-documentation-register-and-spec-pages-p05`, `.fgos/instructions/effective/rules.json` is hidden and its bytes
   differ from the index, and that branch changes `core/instructions`. Plan `261231-1228-backlog-view-off-main` was stopped by the sync half at its
   last phase (`q-xknc5iurvx`, cancelled once the flag was gone).
8. `docs/platform/git/spec.md` section 8, "Store exclusion", says only the cutover grant admits store paths: untrue since `d9a8e9cf90`.
   `docs/platform/agent-context-engine/spec.md` section 7 says units cannot write `rules.json`, while a confined unit may run the regenerate command
   (`runner.confinement.regenerateChain: true`).

9. `paths_outside_scope` (`packages/execution/engine/src/unit_run/git_port.rs`) and `self_widened_paths` (`run.rs`) judge committed paths with
   `fgos_write_scope::matches`, which is false for every `.fgos/` path. A unit that committed its declared file would turn from `pass` to
   `findings`. `matches_write_scope` in `packages/execution/engine/src/assignment/write_scope.rs` already judges both kinds of path correctly.
10. A branch's committed `.fgos/` file wins over the trunk's in every later sync (D2, as today). Two things guard `rules.json`: `domains/coding/AGENTS.md` asks
   for a regenerate after every merge of the target, and `test/setup/instruction-projections.test.mjs` compares the staged file with a fresh render.
11. The discussion's verify command, `cargo test -p fgos-git --test scoped_commit_sync`, names no test target: that file is a module of the target `all`. The
   command in the criteria below was run on one test and works.

`impact-analysis: degraded`: GitNexus is present, its index is 8551 commits behind. It names `start_sync` and `prepare_sync` as the only callers of
`start_sync_inner`, risk low. Cross-check by `rg`: `start_sync` and `prepare_sync` are called by
`packages/execution/engine/src/unit_run/git_port.rs`, `packages/execution/node-addon/src/git/sync.rs` and `apps/fgos/src/wiring/branch_refresh.rs`. Signatures
do not change.

## Approach

The sync and the commit change inside the Git component, so every caller gets them (D1). The engine's scope check has to agree with the commit (fact 9).

**Sync.** Before the merge, for each path that is under `.fgos/`, hidden, changed by the trunk since the merge base, different between HEAD and the
target, and a regular file on disk, reached through real directories, whose bytes or executable bit differ from the index (D2, D3): store its bytes as a Git
blob, then restore it from the index with the flag kept. This runs directly before `git merge`, after the journal recorded the attempt. The file and its
blob id go in the receipt's `warnings`, or in the refusal's detail. The merge then runs as today. A store path that returns to the branch's version
although the trunk changed it is named in `warnings` too. Hidden paths get their flag back after every restore, in the start and in the abort (D5).

D2 words the mechanism as "clear the flag, restore, merge, set the flag again". Fact 3 gives the same result without clearing it, so a process that
dies in between leaves no visible local change behind. The outcome D2 and D5 decide is unchanged.

**Commit.** `scoped_commit` adds to its selection each hidden store file that the request names by its exact path and for which Git would stage a
change, and stages it by clearing the flag, adding and marking again. The engine judges committed paths with `matches_write_scope`.

**Reused:** `refresh_hidden_paths`, `branch_changed_paths`, `tracked_inventory`, `is_store_path`, `same_as_index` (made visible to the crate),
`matches_write_scope`.

**Rejected.**
- `materialize_committed_state`, the precedent the discussion names: it restores all of `.fgos/` and clears every flag. That suits a land candidate
  and breaks D2 and D3 here.
- Deleting the differing file, since an absent one merges: after a refused merge the worktree would hold neither version, and D2 says restore.
- Recording the hidden set in the journal for the abort: a stored format would change for a case the live index answers.
- A separate plan for the commit half: same component, same files, same flag, and plan `270101-2325-documentation-register-and-spec-pages` needs it.

**Assumptions.**
- A1. "An absent file stays absent" (D3) means this change never creates one. Git itself still writes the trunk's version of an absent file during
  the merge, as today.
- A2. "Declared" is the write scope the engine gives the commit. With `runner.confinement.planFootprintWrites: true`, as in this project, that is the
  plan's whole footprint. A declared hidden file that differs is committed even when it already differed before the unit started: the baseline cannot
  see it, and the commit's file list names it.
- A3. An abort marks every `.fgos/` path that HEAD tracks and that differs between HEAD and the target. `worktree create` hides every tracked `.fgos/`
  path, so this can only add the flag to one somebody made visible by hand.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A local file is overwritten that should have been kept | high | criterion 2 for what stays untouched; criterion 1 for the recoverable copy |
| The merge refuses after the restore, for another reason | medium | criterion 1: the refusal names the file and the blob that holds its bytes |
| The flag is lost on a refusal, conflict, abort or interrupted sync | medium | criterion 3 |
| A commit picks up a store file nobody declared | high | criterion 4, beside the two existing store tests; A2 is put to the owner |
| A branch keeps an old `rules.json` over the trunk's | medium | fact 10, and the warning of criterion 3 |
| Killed between clearing and marking in the commit | low | nothing is lost: a resume of the same run commits it; a new run sees a visible or staged change, and the recovery is to unstage it and mark it hidden again |

## Acceptance criteria

Tests are in `packages/git/rust/tests/scoped_commit_sync.rs` unless a criterion names another file, run with `cargo test -p fgos-git --test all scoped_commit_sync`. Each new test is seen red on
the code before the change.

1. [core] With a hidden `.fgos/` file that the trunk changed and whose local bytes differ, `start_sync` answers `done`: HEAD and the disk hold the
   trunk's version, the flag is still set, and `warnings` names the file with the id of a Git blob that holds the replaced bytes. When the merge then refuses for another
   reason, the error's detail names both. A head's refresh passes the warnings on (`cargo test -p fgos --test session_write_publish`). The same holds when the trunk deleted the file (it is gone from HEAD and
   disk), and when it is absent locally the sync still answers `done`.
2. [core] A hidden `.fgos/` file keeps its local bytes when the trunk did not change it, or when the branch already holds the trunk's content. A hidden file outside `.fgos/` with differing bytes, and a directory
   or a linked parent directory where a hidden `.fgos/` file belongs, still refuse `merge-refused` with their content intact.
3. [core] No path loses the hidden flag through a sync that is refused, one that is aborted, one aborted from the state a process death leaves between
   the merge and its record, or one where both sides changed the file; in the last case HEAD keeps the branch's version and `warnings` names it.
4. [core] A scoped commit whose `writes` names a hidden `.fgos/` file by its exact path commits its changed bytes, lists it in `files` and keeps the flag. It leaves
   out a changed hidden `.fgos/` file that is not declared, or only covered by `**` or a directory entry, and does not treat an absent declared one as a
   deletion. A declared one that differs only by line endings does not refuse the commit of the other files. A commit the hook refuses, and one that
   repairs a corrupt object on the way, leave the flag set; the refused one also leaves the bytes.
5. [core] A unit that committed its declared hidden `.fgos/` file ends `pass`, with the file in neither `outOfScope` nor `selfWidened`; an undeclared one
   still counts as out of scope: `cargo test -p fgos-execution-engine --test unit_run`.
6. [core] `docs/platform/git/spec.md` section 8 states both behaviors and no longer says that only the cutover grant admits store paths;
   `docs/platform/agent-context-engine/spec.md` section 7 says who regenerates and commits
   `rules.json`, as `domains/coding/AGENTS.md` does. `fgos doc check` passes.
7. [core][live-proof: supervisor] On the activated release, a `fgos run --sync main` in a linked worktree whose hidden `rules.json` differs locally and was
   changed by main merges with no owner command.

## Non-goals

Hidden files outside `.fgos/`, such as the `.cargo/config.toml` that provisioning marks (D4). Deleting files that a merge writes back into a worktree.
Changing which `.fgos/` files `worktree create` hides. Any new grant for workers, or a change to the hook.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Restore of differing hidden store files before a sync's merge | git | the code is in `packages/git/rust`, which the model gives to `git` |
| Flag kept across a sync's store restores and its abort | git | inside `start_sync_inner` and `abort_sync_scoped` |
| Selection and staging of a literally declared hidden store file | git | extends `scoped_commit` |
| The engine accepts a declared store path in its scope check | execution-core | reuses `matches_write_scope`; no new rule |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Sync takes the trunk's version](phase-01-sync-takes-trunk-version.md) | - | packages/git/rust/src/sync.rs, packages/git/rust/src/worktree.rs, packages/git/rust/tests/scoped_commit_sync.rs, apps/fgos/src/wiring/branch_refresh.rs, apps/fgos/tests/session_write_publish.rs, docs/platform/git/spec.md | 1 | draft |
| 2 | [Commit the declared file, then verify and land](phase-02-commit-declared-file-and-land.md) | 1 | packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/scoped_commit_sync.rs, packages/execution/engine/src/unit_run/git_port.rs, packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/tests/unit_run.rs, docs/platform/git/spec.md, docs/platform/agent-context-engine/spec.md, changelog.d/270102-1313-sync-and-commit-hidden-state-files.md | 2 | draft |

Estimate: about 190 lines of source and 330 of tests.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land sync-and-commit-hidden-state-files/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The commit half is not in the settled discussion; it was added to the row on 2027-01-02 | `q-tt65z4fycy` (Approve, 2027-01-02) |
| The row asks that the macOS node-suite plan's refresh succeeds. That plan is done, so the tests and criterion 7 stand in for it | `q-tt65z4fycy` (Approve, 2027-01-02) |
| D3 says an absent hidden file "stays absent". A1 narrows that: this change never creates one, but Git itself writes the trunk's version during the merge, as today | `q-tt65z4fycy` (Approve, 2027-01-02) |
| A2: a run of a plan commits every hidden `.fgos/` file the plan's footprint names by exact path, even when the unit's own `--writes` leaves it out | `q-tt65z4fycy` (Approve, 2027-01-02) |

### Split

Two serial phases and one land: both edit the same test file and spec section, and a mistake in one does not spoil the other. One revert undoes both.

## Owner questions

`q-tt65z4fycy`, the approval question: answered `Approve` by the owner on 2027-01-02. It approves the run frame and the four items above.

## Reality check

Reader: two fresh agents that did not write the plan, 2027-01-02, on the draft landed as `065e6dc23a`: one reality check, one red team. Nobody but the
planner has read the corrections below.
Worst case: a hand edit to a hidden file such as `.fgos/config.yaml` is replaced by a sync, and the merge then refuses for another reason, so the worktree
holds neither the edit nor the trunk's version; the edit is recoverable from the blob id the refusal names, until Git prunes it. With both halves, a branch that
committed `rules.json` keeps its older copy over the trunk's after a sync until it is regenerated; if nobody does and no check notices, a land removes rules.
Not checked: no Rust path was run with the change, no kill was injected, and the engine finding was read, not reproduced. Whether the test selector
always picks the test that catches a stale `rules.json` is not known. Histories with several merge bases, macOS and Windows were not tried.

| finding | disposition |
|---|---|
| The engine's scope check never accepts a `.fgos/` path, so a unit that commits its declared file ends `findings`, or lists it as self-widened (both readers) | accepted: confirmed in the code; fact 9, criterion 5 and the engine files are in phase 2 |
| With `planFootprintWrites` on, "declared" means the plan's footprint, not the unit's `--writes` | accepted: A2, and under Beyond the rule |
| Once a branch commits `rules.json`, every later sync silently keeps its copy over the trunk's | accepted: in part. D2 fixes which side wins, so the sync now warns and the spec says to regenerate. A guard does exist: fact 10 |
| A1 narrows D3, "stays absent" | accepted: under Beyond the rule |
| A file that differs only by line endings is selected, stages nothing, and refuses the whole commit | accepted: the commit selects by what Git would stage; criterion 4 |
| An abort after an interrupted sync loses the flag of an unmerged path, or of one restored before the process died | accepted: the abort marks every `.fgos/` path the merge could touch; criterion 3 |
| The corrupt-object retry removes index entries, so clearing the flag fails or the flag is lost | accepted: phase 2 step 3; criterion 4 |
| The sync replaces local bytes when the branch already holds the trunk's content, where the merge would not touch the file | accepted: the path must also differ between HEAD and the target; criterion 2 |
| The overwrite happens before the journal records the attempt, and is silent on a refusal and in a head's refresh | accepted: restore directly before the merge, files named in the refusal's detail, warnings passed through `branch_refresh.rs`; criterion 1 |
| "A retry commits" after a kill is false for a new run | accepted: risk map corrected, with the recovery |
| A revert does not bring back overwritten bytes | accepted: the bytes are stored as a Git blob first, and the rollback says so |
| A symbolic link in a parent directory is replaced by a real directory | accepted: such a path is skipped in both halves; criterion 2 |
| A directory entry such as `.fgos/instructions` would commit every differing hidden file under it | accepted: a hidden file needs an exact file entry; criterion 4 |
| The impact-analysis posture was recorded as degraded | rejected: the capability is present, but its index is 8551 commits behind, which the gate calls degraded; the result is now recorded |
| The context-engine spec says the pre-land verification regenerates the file | accepted: corrected in phase 2 |
| A3 could hide a path that was visible | accepted: criterion 3 now says no path loses the flag |
| Two running plans share files | accepted: named under Risks; `resource-check` reports no blocking overlap |
| An `index.lock` held by another process could make the re-mark fail | deferred: suspected only; the risk map's recovery covers the state it leaves |

## Risks and rollback

- **Failure modes.** The risk map above. The worst one is overwriting a local file that someone needed.
- **Shared files.** `261224-0746-git-status-one-journal-scan` (running) also edits `worktree.rs` and the Git spec: expect to merge by hand.
- **Rollback.** Revert the land commit. No stored format, contract schema or configuration changes. A revert does not bring back local bytes a sync has replaced:
  they are in the blob its warning named, until Git prunes unreachable objects.
