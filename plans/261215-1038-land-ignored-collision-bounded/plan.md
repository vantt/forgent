---
contract: plan-v1
title: "A land never lists the whole ignored tree: collision and commit checks read only what they compare, and an output-limit refusal names its Git read"
status: running
priority: P1
blockedBy: []
footprint:
  - plans/261215-1038-land-ignored-collision-bounded/**
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/driver.rs
  - packages/write-scope/src/lib.rs
  - packages/git/rust/tests/support/ignored_tree.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/git/rust/tests/publication.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - changelog.d/261215-1038-land-ignored-collision-bounded.md
lead: head:lead-forgent-261215-1038-land-i-4bf0f
host: fg-server2-jdp2bv
base: 26ef4b5a0e69025bc7f5148ad5ba00aa42991d3a
source:
  - p-w5meuxhkgy
created: 2026-12-15
---

# A land never lists the whole ignored tree

Backlog row: p-w5meuxhkgy (with p-lanlilkssr merged into it).

## Facts checked on 2026-12-15

**Cause.** Three places in the Git crate list every ignored file of the checkout and throw almost all of it away. Each
is bounded by `PATH_LIMIT` (64 MiB, `packages/git/rust/src/driver.rs:15`), so build output anywhere in the checkout
decides whether a land works. The branch never matters.

| Read | Where | What it needs the list for |
|---|---|---|
| A | `GitDriver::ignored_checkout_collisions`, `refs.rs:568`; called by `land_gate` (`land.rs:659`) and the checked-out fast-forward (`refs.rs:998`) | incoming tree paths that meet an ignored file on disk |
| B | rollback snapshot before staging, `scoped_commit.rs:1661` | ignored files inside the request's `writes` |
| C | rollback after a failed commit, `scoped_commit.rs:1882` | the same |

In the main checkout the list was 64,181,373 bytes on 2026-12-12 (95.6% of the bound) and
44,866,644 bytes on 2026-12-15. With `--directory`, which collapses a wholly ignored directory to `dir/`, the same
question takes 33,067 bytes and 0.05 s instead of 1.1 s.

**The row's open point (is there more than one overflowing read?): yes, and the recorded messages tell them apart.**
A contained read fails as a bare `git-output-limit`; a borrowed read adds `borrow-output-limit: stdout`
(`borrow_failure`, `driver.rs:245`). The head tickets hold three message shapes:

| Message | Reached through | Read |
|---|---|---|
| `prepare: git-output-limit` | `fgos land <branch>` | A. Of the reads in `land_gate`, the target-to-candidate diff is borrowed, so it would carry the suffix; the incoming tree list is 1.1 MB |
| `fast-forward main: git-output-limit` | the sync step's catch-up, `land_gate` at `land.rs:2250` | A |
| `git-output-limit: borrow-output-limit: stdout` | `fgos land --paths` | B (inferred from the code path and the suffix; the tickets do not name the command) |

Time to failure differs because the gates run before the slotted prepare, not because the reads differ. The 713-path
land fits A: its diff would have failed as a borrowed read. Attribution is by message shape and code path, not by a
captured command, because the refusal does not name one. This plan fixes that too, so any read left over names itself.

**What the list holds (main checkout, 2026-12-15).** About 463,000 paths of about 105 bytes each. Compiler output is about
half of the bytes, run records under `.fgos/assignments` about 40%. Over the last 12 merges on main a land changed 3 to
277 paths. The list answers "what is ignored here?", while the land only needs "is something in the way of the paths I
am about to write?".

**The list is not needed (revised 2026-12-15 after the owner's objection).** The first version of this plan only
collapsed the list. `read-tree -m` writes only paths that differ between the old and the new tree, so only those can
overwrite anything. A prototype that looks those paths up on disk, and asks Git about a path only when something is
there, gave the same answer as the full listing in 10 of 10 shapes, and took 0.02 s on two real merges of 277 and 135
paths with no hit.

**Prior art.** Read A came with the dormant Land (`78429d1dda`) and was never bounded. `GitDriver::ignored_entries`
(`worktree.rs:402`) runs a collapsed listing for worktree removal, which does need the whole answer; it stays. `restore.rs`
already excludes `.fgos` by pathspec. Commit `ba80b4dc7d` covers grouped path reads only. `StepTimes` is the precedent
for putting facts of a stopped child in `detail`.

**Git behaviour measured with Git 2.53.0, which the fix depends on.**

- A pathspec inside an ignored directory lists that directory's files, and a pathspec that matches nothing is not an
  error.
- 20,755 empty files under a 3,377-byte deep ignored path give a 70,255,675-byte list after about 1 s of setup. That
  reproduces the real overflow with no test-only bound.

## Outcome

Landing a branch, landing paths and catching up main work however much ignored build output the checkout holds. They
still refuse to overwrite an ignored file. If any Git read does pass its output bound, the refusal says which Git
command, which stream and what bound.

## Acceptance criteria

1. [core] With an ignored listing over 64 MiB, `prepare_land` succeeds. The test in
   `packages/git/rust/tests/land_crash_matrix.rs` fails with `git-output-limit` on the base commit.
2. [core] With the same tree, a scoped commit whose `writes` lie elsewhere succeeds, and one refused by a hook restores
   its files. The test in `packages/git/rust/tests/scoped_commit_sync.rs` fails with `git-output-limit` on the base
   commit.
3. [core] An incoming path that meets an ignored file is still refused, or left pending for `.fgos`, in every shape
   listed in phase 1 step 3. An ignored directory holding no file is not a collision. Proof:
   `packages/git/rust/tests/refs_remote.rs`, and the existing
   `ignored_store_collision_is_terminal_after_post_cas_crash` unchanged.
4. [core] A `git-output-limit` refusal, contained or borrowed, carries `detail.command`, `detail.stream` and
   `detail.limitBytes`, and its `detail.diagnostic` states them in one line with no path, URL or config value. Proof:
   `output_ceiling_and_borrow_gate` in `driver.rs` and one borrowed case in `packages/git/rust/tests/publication.rs`.
5. [core] `rg -n '"--ignored"' packages/git/rust/src` shows only the worktree-removal listing in `worktree.rs`,
   which this plan does not touch, and pathspec-bounded listings in `refs.rs` and `scoped_commit.rs`.
6. [core] `cargo test -p fgos-git -p fgos-write-scope` passes, and the closing gate shows no new red against the branch
   point.
7. [core][live-proof: supervisor] On the first activated release that carries the fix, a branch land and a `--paths`
   land pass prepare, and `fgos friction list` shows no later `git-output-limit` from a land on that release.

## Non-goals

- Raising `PATH_LIMIT`. It would only move the failure date.
- Cleaning compiler output and run records. Their growth is a separate defect with its own backlog row; after this plan
  it costs disk, and no longer decides whether a land works.
- Other listings (`ls-tree`, `ls-files --stage`, untracked status): they follow tracked or untracked content, not build
  output. The named refusal covers them if one ever overflows.
- Naming the command of a `git-timeout`. It already carries its step times.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| collision check that looks up only the paths the move writes | `git` | survivor: `ignored_checkout_collisions` (`packages/git/rust/src/refs.rs`), same two callers; retired: its full ignored listing and its whole-tree `ls-tree` |
| one helper that lists ignored files inside a write scope | `git` | replaces the two full listings in `packages/git/rust/src/scoped_commit.rs` |
| command, stream and bound in the output-limit failure | `git` | extends the existing `child_failure` detail; the code `git-output-limit` does not change |

`prefix` in `packages/write-scope/src/lib.rs` becomes public. It is existing code, not a new mechanism.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Bound the ignored reads and name an overflow](phase-01-bound-ignored-reads.md) | - | packages/git/rust/src/refs.rs, packages/git/rust/src/land.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/src/driver.rs, packages/write-scope/src/lib.rs, packages/git/rust/tests/support/ignored_tree.rs, packages/git/rust/tests/refs_remote.rs, packages/git/rust/tests/land_crash_matrix.rs, packages/git/rust/tests/scoped_commit_sync.rs, packages/git/rust/tests/publication.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261215-1038-land-ignored-collision-bounded.md | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> --test test/git/inspect.test.mjs | lead |
| only if that land is itself refused `git-output-limit` | fgos supervisor raise --kind coordination-help --ref plan:261215-1038-land-ignored-collision-bounded --reason "own land hit the bound this plan removes" | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase and one land: the edits are small, share one crate and one test fixture, and lands stay exposed until all of
them are in; reverting the single merge restores the old behaviour and no stored data changes shape.

## Owner questions

None.

## Risks and rollback

- **A collision is missed and an ignored file is overwritten.** This is the worst case. Steps 2 and 3 of the phase list
  every shape, each has a test case, and anything the probe cannot read is refused, never treated as free.
- **This plan's land runs on the old release.** The list is 44.9 MB today, about 22 MB under the bound, but gates add
  build output. If it is refused, do not retry blind: use the third host step.
- **The fix helps only once a release carries it.** Merging does not change plain `fgos` (criterion 7).
- **Overlap with `261213-0816-narrow-test-evidence` phase 7**, whose parked branch adds `tests/all.rs` and edits
  `Cargo.toml` in the Git crate. The test files keep their paths. Whoever lands second registers the new support module
  the way the tree then does it.
- **Rollback.** `git revert -m 1` of the land commit.
