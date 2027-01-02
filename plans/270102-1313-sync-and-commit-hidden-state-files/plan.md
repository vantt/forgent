---
contract: plan-v1
title: "A sync takes the trunk's version of a hidden .fgos file, and a unit's commit includes the one it declared"
status: draft
blockedBy: []
base: 20e1405c239b90ffe218a1f424e4cc150885d171
footprint:
  - packages/git/rust/src/sync.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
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
- A unit that declares a `.fgos/` file by name and rewrites it gets that file in its commit, instead of a commit that silently lacks it.
- Neither operation loses the hidden flag.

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

`impact-analysis: degraded`: no GitNexus tool is in this session. Callers by `rg`: `start_sync` and `prepare_sync` are called by
`packages/execution/engine/src/unit_run/git_port.rs`, `packages/execution/node-addon/src/git/sync.rs` and `apps/fgos/src/wiring/branch_refresh.rs`. Signatures
do not change.

## Approach

Both halves stay inside the Git component, so every caller gets them (D1).

**Sync.** Before the merge, for each path that is under `.fgos/`, hidden, changed by the trunk since the merge base, and a regular file on disk whose
bytes or executable bit differ from the index (D2, D3): restore it from the index with the flag kept, and name it in the receipt's `warnings`. The
merge then runs as today. Restored store paths get their flag back right after the restore, in the start and in the abort (D5).

D2 words the mechanism as "clear the flag, restore, merge, set the flag again". Fact 3 gives the same result without clearing it, so a process that
dies in between leaves no visible local change behind. The outcome D2 and D5 decide is unchanged.

**Commit.** `scoped_commit` adds to its selection each hidden store file that the request declares literally and whose regular file on disk differs
from the index, and stages it by clearing the flag, adding and marking again.

**Reused:** `refresh_hidden_paths`, `branch_changed_paths`, `tracked_inventory`, `is_store_path`, `same_as_index` (made visible to the crate),
`fgos_write_scope::matches_including_store`.

**Rejected.**
- `materialize_committed_state`, the precedent the discussion names: it restores all of `.fgos/` and clears every flag. That suits a land candidate
  and breaks D2 and D3 here.
- Deleting the differing file, since an absent one merges: after a refused merge the worktree would hold neither version, and D2 says restore.
- Recording the hidden set in the journal for the abort: a stored format would change for a case the live index answers.
- A separate plan for the commit half: same component, same files, same flag, and plan `270101-2325-documentation-register-and-spec-pages` needs it.

**Assumptions.**
- A1. "An absent file stays absent" (D3) means this change never creates one. Git itself still writes the trunk's version of an absent file during
  the merge, as today.
- A2. A hidden file that is declared literally and differs from the index is committed even when it already differed before the unit started: the
  baseline cannot see it, and the commit's file list names it.
- A3. In an abort, a store path the merge had removed from the index is marked hidden again; `worktree create` hides every tracked `.fgos/` path.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A local file is overwritten that should have been kept | high | criteria 1 and 2: outside `.fgos/`, unchanged by the trunk, or not a regular file stays untouched |
| The merge refuses after the restore, for another reason | medium | the local bytes are gone by then; `refuse_lossy_merge` runs first, criterion 3 checks the flags, the owner is told in the approval |
| The flag is lost on a refusal, conflict or abort | medium | criterion 3 |
| A commit picks up a store file nobody declared | high | criterion 4, beside the two existing store tests |
| Killed between clearing and marking in the commit | low | the file is then an ordinary visible change that a retry commits |

## Acceptance criteria

All tests are in `packages/git/rust/tests/scoped_commit_sync.rs`, run with `cargo test -p fgos-git --test scoped_commit_sync`. Each new test is seen red on
the code before the change.

1. [core] With a hidden `.fgos/` file that the trunk changed and whose local bytes differ, `start_sync` answers `done`: HEAD and the disk hold the
   trunk's version, the flag is still set and `warnings` names the file. The same holds when the trunk deleted the file (it is gone from HEAD and
   disk), and when it is absent locally the sync still answers `done`.
2. [core] A hidden `.fgos/` file the trunk did not change keeps its local bytes. A hidden file outside `.fgos/` with differing bytes, and a directory
   standing where a hidden `.fgos/` file belongs, still refuse `merge-refused` with their content intact.
3. [core] The set of hidden paths is the same before and after a sync that is refused, one that is aborted, and one where both sides changed the
   file; in the last case HEAD keeps the branch's version.
4. [core] A scoped commit whose `writes` names a hidden `.fgos/` file literally commits its changed bytes, lists it in `files` and keeps the flag. It leaves
   out a changed hidden `.fgos/` file that is not declared or only covered by `**`, and does not treat an absent declared one as a deletion. A commit the
   hook refuses leaves the bytes and the flag as they were.
5. [core] `docs/platform/git/spec.md` section 8 states both behaviors and no longer says that only the cutover grant admits store paths;
   `docs/platform/agent-context-engine/spec.md` section 7 no longer contradicts a unit committing a declared `rules.json`. `fgos doc check` passes.
6. [core][live-proof: supervisor] On the activated release, a `fgos run --sync main` in a linked worktree whose hidden `rules.json` differs locally and was
   changed by main merges with no owner command.

## Non-goals

Hidden files outside `.fgos/`, such as the `.cargo/config.toml` that provisioning marks (D4). Deleting files that a merge writes back into a worktree.
Changing which `.fgos/` files `worktree create` hides. Any new grant for workers, or a change to the hook.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Restore of differing hidden store files before a sync's merge | git | extends `refresh_hidden_paths` |
| Flag kept across a sync's store restores and its abort | git | inside `start_sync_inner` and `abort_sync_scoped` |
| Selection and staging of a literally declared hidden store file | git | extends `scoped_commit` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Sync takes the trunk's version](phase-01-sync-takes-trunk-version.md) | - | packages/git/rust/src/sync.rs, packages/git/rust/src/worktree.rs, packages/git/rust/tests/scoped_commit_sync.rs, docs/platform/git/spec.md | 1 | draft |
| 2 | [Commit the declared file, then verify and land](phase-02-commit-declared-file-and-land.md) | 1 | packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/scoped_commit_sync.rs, docs/platform/git/spec.md, docs/platform/agent-context-engine/spec.md, changelog.d/270102-1313-sync-and-commit-hidden-state-files.md | 2 | draft |

Estimate: about 110 lines of source and 170 of tests.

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
| The commit half is not in the settled discussion; it was added to the row on 2027-01-02 | pending: the approval question |
| The row asks that the macOS node-suite plan's refresh succeeds. That plan is done, so the tests and criterion 6 stand in for it | pending: the approval question |

### Split

Two serial phases and one land: both edit the same test file and spec section, and a mistake in one does not spoil the other. One revert undoes both.

## Owner questions

The approval question; its id is added once asked.

## Reality check

Pending.

## Risks and rollback

- **Failure modes.** The risk map above. The worst one is overwriting a local file that someone needed.
- **Rollback.** Revert the land commit. No stored format, contract schema or configuration changes, so nothing else has to be undone.
