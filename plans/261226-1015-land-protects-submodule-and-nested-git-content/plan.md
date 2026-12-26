---
contract: plan-v1
title: "A move of a checkout never deletes what a submodule path or a nested repository holds"
status: draft
blockedBy: []
base: b5c1b7df951ab6803cf7339f2be8390b1d39b7e1
footprint:
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/sync.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/land_push_catch_up.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - docs/platform/git/spec.md
  - changelog.d/261226-1015-land-protects-submodule-and-nested-git-content.md
  - plans/261226-1015-land-protects-submodule-and-nested-git-content/**
source:
  - plans/discussions/ds-r7db6gv3gb-discover-p-zp66dwzjhn/DISCUSSION.md
  - p-zp66dwzjhn
created: 2026-12-26
---

# A move of a checkout never deletes what a submodule path or a nested repository holds

Mode: standard (flags: data loss, existing covered behaviour, one more caller of a shared check). Not `small`: the loss
sits in three Git operations, and the third relies on the check the first one extends.

## Outcome

Three fgOS operations rewrite files in a checkout: a land with its catch-up of the main checkout, the fast-forward of a
linked worktree, and Sync, which merges the trunk into a worktree. After this plan none of them deletes files Git does
not track because the incoming change replaces a submodule, or a tracked directory that holds its own repository. The
operation refuses before it moves anything, names the path, and leaves every byte in place. A scoped commit that a hook
refuses no longer deletes a nested repository that was there before.

## Facts, checked on 2026-12-26

Probe tests against the real doors at `b5c1b7df95`, Git 2.53.0. Method and full tables:
[reports/planner-261226-1015-loss-probes.md](reports/planner-261226-1015-loss-probes.md).

| Incoming change | Fast-forward today | Sync today |
|---|---|---|
| submodule path becomes a file (or symlink) | finishes, all content lost, its repository included | finishes, content lost |
| submodule path becomes a directory with a file at the same name | finishes, that ignored file lost | finishes, file lost (plain `git merge`) |
| submodule removed, or only its commit changes | content kept | not probed |
| tracked directory with its own repository becomes a file | finishes, repository lost | finishes, repository lost |
| the same directory becomes a submodule | content kept | not probed |
| a plain ignored file at an incoming path | refused (fixed on 2026-12-15) | finishes, file lost |

Land and catch-up call the same check as the fast-forward (`land_gate`), so they share its gap; that is by reading, and
phase 1 shows both red first. A scoped commit replaces neither path itself: what can delete content around one is the
Sync before it, the catch-up after it and its own rollback, and each has a criterion below.

This answers the two open points of the discussion:

- **D3**: only a replacement by a file, a symlink or a directory with a colliding name loses content. Removal does not,
  so the check may keep ignoring deletions as such. It must still read them, because "submodule becomes a directory" is
  reported by Git as a deleted submodule plus added files.
- **D4**: half right. The catch-up reaches the shared check. **Sync does not**: it runs `git merge`, which overwrites
  ignored files without a word. The rollback after a refused hook does not replace a submodule, but it **deletes a nested
  repository hidden by an ignore rule** inside the declared `writes`: that path is remembered as `n/` before the commit
  and looked up as `n` afterwards.

## Acceptance criteria

1. [core] A checked-out fast-forward refuses `checkout-preflight-failed`, its diagnostic names the path, and branch,
   index and files are unchanged, when the move turns into a file, a symlink or a colliding directory a submodule path
   that holds content: with its own repository, without one, and lying inside a directory that becomes a file. The same
   when a tracked directory, or one below it, holds its own repository and becomes a file, with nothing else untracked.
   Once the content of a submodule path is moved out and its directory left empty, the same move goes through.
   Proof: `replaced_submodule_and_nested_repository_content_is_preserved` in
   `packages/git/rust/tests/refs_remote.rs`; each shape is red on the code before the fix.
2. [core] The check still lets through what loses nothing: an empty submodule directory, one that holds only
   empty directories, a changed submodule commit, a removed submodule, a tracked directory with no ignored file inside
   that becomes a submodule, a directory holding a populated submodule that becomes a submodule itself, and a submodule
   that becomes a directory with no colliding name or with a submodule where a directory already stands. Proof:
   `moves_that_keep_submodule_and_nested_repository_content_are_not_collisions` in the same file. It asserts that the
   answer is not `checkout-preflight-failed` and that the content is alive.
3. [core] A land and a catch-up of the main checkout each refuse `main-checkout-dirty-overlap` naming the path for both
   cases outside `.fgos/`, before main moves, and the content stays. Proof, both red before the fix:
   `land_refuses_to_replace_submodule_or_nested_repository_content` in `packages/git/rust/tests/land.rs` and
   `catch_up_refuses_to_replace_submodule_or_nested_repository_content` in
   `packages/git/rust/tests/land_push_catch_up.rs`.
4. [core] Sync refuses `merge-refused`, its error text names the path, and leaves no open merge, no open journal chain
   and every byte in place, when its merge would replace content of either case or a plain ignored file, outside `.fgos/`. The next Sync
   goes through once the content is moved away. Proof: `sync_refuses_a_merge_that_would_overwrite_ignored_content` in
   `packages/git/rust/tests/scoped_commit_sync.rs`, red before the fix.
5. [core] A scoped commit refused by a hook does not remove an existing nested repository inside `writes`, whether an
   ignore rule hides it or not, and still removes one the hook created. What the hook itself edits inside an existing one
   is not undone, as today. Proof:
   `refused_hook_keeps_an_existing_nested_repository_and_removes_a_new_one` in the same file; its ignored half is red
   before the fix.
6. [core] `docs/platform/git/spec.md` no longer lists the "Known older gaps" of the ignored collision check, and states
   the rule, the Sync refusal and the rollback rule. Check: `rg -n "Known older gaps" docs/platform/git/spec.md` finds
   nothing.
7. [core] `cargo test -p fgos-git` passes, and no existing assertion about a refusal or a surviving file is removed.

## Non-goals

- Content Git does track, and untracked content outside these replacements: refused or kept as today.
- Ignored paths under `.fgos/`: a land keeps its present answer (the checkout is left behind, the bytes stay), and Sync
  keeps its present handling of store paths.
- `fgos main-checkout-reset` and SafeRestore: they have their own collision rule.
- A fast-forward over a populated submodule that only changes commit or is removed ends in `checkout-recovery-required`
  after the branch moved. Nothing is lost. Found while probing; row `p-nmtxgov2me`.
- Content that appears between the check and the move. The lock covers fgOS, not raw Git, as today.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Judge replaced submodule and nested-repository content | `git` | extends `ignored_checkout_collisions`, no second check (D1); at: packages/git/rust/src/refs.rs |
| Sync asks the same check before it merges | `git` | third caller of the one check, on the tree of the existing `merge_tree`; at: packages/git/rust/src/sync.rs |
| One spelling for a nested repository in the rollback inventory | `git` | the spelling `dirty_paths` already uses; at: packages/git/rust/src/scoped_commit.rs |

## Design

### The rule (D1, D2)

`ignored_checkout_collisions` keeps its shape: find what stands in the way of each written path, then judge only that.
It reads modes as well as names (`diff --raw` in place of `--name-only`, deletions included), and adds two judgements
for a hit it did not already report:

1. **Replaced submodule.** Take every path that was a submodule in the old tree and is not one in the new. When a
   written path's hit is that path, lies above it or lies below it, look at the deeper of the two on disk. Anything
   there other than empty directories is a collision, except a directory where the written path is itself a submodule:
   Git leaves such a directory as it is.
2. **Nested repository.** When the hit is a directory and the written path is not itself a submodule, any entry named
   `.git` below it, file or directory, is a collision.

Neither walk follows a symlink, and each stops at its first find. A walk runs only under a directory the move replaces
by a file, so its cost follows the move. The other rules stay, names outside UTF-8 included.

A clean, populated submodule also refuses, though its commits might exist elsewhere. Proving that would mean reading
another repository's refs and remotes. The way out is to move the content out, leave the submodule's
directory empty and run the operation again (with the directory gone, Git reports a deletion and the door refuses the
checkout as dirty). No text of this plan, the spec or a refusal may advise a bare `git submodule deinit`: it deletes the
submodule's ignored files without asking.

### Naming the path (D2)

The land's refusal already names its path. The fast-forward's `checkout-preflight-failed` does not; it gets the first
collision as its diagnostic.

### Sync

After the admission of earlier operations and before it opens its own journal chain, Sync computes the merged tree with the existing `merge_tree` (HEAD and target, no
index or checkout touched) and asks the check about the move from HEAD to that tree. A collision outside `.fgos/`
refuses `merge-refused`, the cause the unit runner already understands for "Git would not start this merge", so no caller
changes. The sentence naming the path goes in the diagnostic and in the error's text output, where Git's own message for
this cause stands today, so the result of the run shows it. When Git answers that the two commits cannot be merged
(`merge-tree-failed`), Sync answers `merge-refused` as today. A timeout, an output limit or a failed check keeps its own
cause: the runner reports `merge-refused` as a policy refusal, and a slow machine is not one.

### Rollback

`written_ignored_paths` drops the trailing slash Git prints for a nested repository, as `dirty_paths` does. The existing
filter then recognises the repository both before and after the commit.

### Alternatives rejected

- `git merge --no-overwrite-ignore` for Sync: Git honours it only for a fast-forward, and Sync always merges `--no-ff`.
- A separate check in Sync: a second mechanism, against D1.
- Refusing every move that touches a submodule: it would block ordinary submodule updates, which lose nothing.
- Asking Git from inside the submodule what is untracked: it misses unpushed commits, and a submodule path without a
  repository cannot be asked at all.

### Prior art

The check, its pathspec grouping and the shape tests come from `261215-1038-land-ignored-collision-bounded`, whose
random review found 19 losing moves and left them to this row. `raw_entries` in `scoped_commit.rs` already parses
`--raw -z` records; its record loop is shared, not copied. `merge_tree` is in `inspect.rs`.

impact-analysis: full by `fgos dispatch decide`, cross-checked with `rg` because the tool reports only one of the
check's two callers: the fast-forward (`refs.rs`) and `land_gate` (`land.rs`), which serves prepare, publish and
catch-up. `written_ignored_paths` has two callers, both in the scoped commit. `start_sync` and `prepare_sync` are called
by the unit runner and the Node addon.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The shared check sees replaced submodules and nested repositories](phase-01-check-sees-replaced-content.md) | - | packages/git/rust/src/refs.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/refs_remote.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/land_push_catch_up.rs | 1 | draft |
| 2 | [Sync asks the check, the rollback keeps nested repositories, then integrate](phase-02-sync-and-rollback.md) | 1 | packages/git/rust/src/sync.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/scoped_commit_sync.rs, docs/platform/git/spec.md, changelog.d/261226-1015-land-protects-submodule-and-nested-git-content.md | 2 | draft |

Estimate: about 150 lines of source, 350 of tests.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the plan branch | fgos land 261226-1015-land-protects-submodule-and-nested-git-content/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Sync newly refuses when its merge would overwrite an ignored file, plain ignored files included. The discussion (D4) assumed Sync already used the check; it does not. | q-3c5dtfe2wp |
| A clean, populated submodule refuses too, although D2 speaks of content that "would be lost" and its commits may exist elsewhere. Its content must then be moved out by hand, leaving the directory empty, in every checkout that holds it. | q-3c5dtfe2wp |
| Sync still overwrites an ignored file under `.fgos/` that the trunk now tracks, as today; D2 names no such exception. A land keeps those bytes. | q-3c5dtfe2wp |
| The rollback after a refused hook is repaired as well. The row does not name it; D4 asked to look, and it deletes data. | q-3c5dtfe2wp |

### Split
Two serial phases and one land: phase 2 calls what phase 1 extends, and one revert undoes both.

## Owner questions

q-3c5dtfe2wp: approval of this plan with its four Beyond-the-rule items and its run frame. Answered `Approve` by the owner on 2026-12-26.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and changed nothing in the repository. It
read the plan, then the corrections; the last wording fixes after its recheck were not read again.
Worst case: a project that replaces a submodule by its own files as a plain directory is refused in every checkout where
that submodule is populated, and each must be cleared by hand; nothing is lost. This repository tracks no submodule. Of
its 113 worktrees none holds an ignored file, outside `.fgos/`, where main now has one, so Sync would newly refuse none
today. The rule has no threshold; the reader ran a model of it against real Git on about 5,800 random moves and it missed
no loss.
Not checked: the rule in Rust; a real land or catch-up with these shapes; the time of `merge-tree` on diverged branches
or under load; custom merge drivers, other Git versions, macOS and Windows.

| finding | disposition |
|---|---|
| The way out the plan named, `git submodule deinit`, deletes the ignored files it should protect | accepted: the way out is to move the content out and leave the directory empty; the plan forbids the advice; criterion 1 proves the way out |
| The submodule judgement refuses harmless moves whose incoming path is itself a submodule, against criterion 2 | accepted: exempted in The rule; both shapes added to criterion 2 and phase 1 |
| The row asks for a land test; the plan had only a catch-up test | accepted: criterion 3 has one of each; Facts says how a scoped commit is covered |
| A timeout of `merge_tree` would be reported as a policy refusal | accepted: only `merge-tree-failed` maps to `merge-refused`; Design and phase 2 step 2 |
| The path does not reach the result of a run | accepted: the sentence also goes in the error's text output; criterion 4 |
| The Sync check could hide a pending operation | accepted: it runs after admission |
| "As it was" in criterion 5 is too strong | accepted: narrowed to "does not remove" |
| The `.fgos/` exception was only under Non-goals | accepted: added to Beyond the rule, and to criteria 3 and 4 |
| Recheck: moving the whole submodule directory away leads to another refusal (`checkout-dirty`), and a missing directory never reaches the check | accepted: way out and criterion 2 corrected |
| Recheck: preparing a land moves nothing, so a test that only prepares cannot show the loss | accepted: phase 1 step 1 publishes too, and covers the gate at publish |

## Risks and rollback

| risk | level | what proves it |
|---|---|---|
| The check refuses a move that loses nothing and blocks ordinary lands | medium | criterion 2, and every existing test of `fgos-git` passes unchanged |
| Sync stops unit runs that went through before, because an ignored leftover sits where the trunk now has a file | medium | wanted: that file is overwritten today. The refusal names the path; criterion 4 shows Sync goes through once it is moved |
| The merged tree differs from what `git merge` writes | low | both use Git's `ort` merge on the same two commits; criterion 4 covers a conflicted merge too |
| Sync gets slower by one `merge-tree` | low | phase 2 measures it on this repository and reports it |
| `261226-1233-drop-declared-files-from-land-and-sync` (a draft) also changes `sync.rs`, `land.rs` tests and `scoped_commit_sync.rs` | low | whichever lands second refreshes; the criteria here are about behaviour, not about those signatures |

Rollback: `git revert` of the land. No stored format changes.
