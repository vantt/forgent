# Phase 4: A discussion branch is always usable

Capability: `code:implement`. Decision: D19 (with D9). Criterion: 8. Rows: `p-ek72npfrkg`, `p-d755jkcoyt`, `p-xhjljneehs`.

## Inputs
- §6.2 and §3 point 11 of the discussion. `ensure_worktree` (`head_session/start.rs`), `save_in` (`session_write_publish.rs`), `save_paths`
  (`packages/run-supervisor/rust/src/head_request.rs`), `packages/git/rust/src/sync.rs`, and its use in
  `packages/execution/engine/src/unit_run/git_port.rs`. `fetch_trunk` (`supervision.rs`) exists; call it, do not copy it.

## Files
As the phase table. The refresh is a new leaf module, `wiring/branch_refresh.rs`; the trunk fetch moves there from `supervision.rs` or is passed
in, since test crates include `session_write_publish.rs` by path without `supervision`. `packages/git` is not changed; if it must be,
stop and say why.

## Steps
1. Reproduce first: a test that cuts the branch from a stale `origin/main` and then lands, red with an add/add conflict.
2. Start on an existing discussion: the branch's starting commit must contain `plans/discussions/<dir>/DISCUSSION.md`. If not, fetch the
   trunk once and look again. Still not there: refuse `head-discussion-missing`, naming the path and the commit looked at. No session and
   no worktree is left behind.
3. A branch or worktree that exists already and lacks the file, or is behind, goes through step 4 before the session starts.
4. `refresh(checkout, writer)`, one function: fetch the trunk, stop when the branch holds it, else `start_sync` under the checkout's
   custody. Clean: committed by the host. A conflict: leave the merge open with its markers in the files and answer
   `refresh: { state: "conflicted", paths }`. A conflict outside the head's `writes`, or a dirty file the merge would touch: abort, change
   nothing, and name it; a start then goes on with a warning, unless the discussion file is missing. The fetch gets 15 s: a request ends at
   60 s.
5. `session save`: commit the named paths as today, then refresh only when main changed a path this branch also changed: main gets about 21
   commits an hour, and a merge per save would bury the discussion's own commits. Starts and lands refresh whenever the branch is behind. The save has succeeded even when the refresh cannot run (origin away,
   lock busy): the answer says `behind` and why, and exits 0. With a merge open, the save concludes it through `continue_sync`, then commits
   the other named paths, and answers what each commit holds. While a marker is left, or a conflict without markers (one side deleted the
   file) is not among the named paths, it is refused `save-conflict-open`, naming the files. That code raises no `coordination-help`.
6. Only a head whose worktree is its session's own (`worktree.session` in the permission table) is refreshed. A lead's plan branch is not.
7. A crash or a rotation: `continue_sync` refuses any writer but the one that began. Read the pending operation's id and its recorded writer
   (`list_pending`, `pending_writers`) and continue or abort as that writer, only in this worktree and only when that writer is this role's
   earlier session. **Before any abort, copy the bytes of every dirty file inside the head's `writes`, and put them back after it:** an abort
   restores merged paths from HEAD and would drop an edit made since. Nobody has to run git.
8. The answer of save, the refusals, the spec.

## Verify
`cargo test -p fgos --test session_write_publish`, `cargo test -p fgos --test all head_session`, `cargo test -p fgos-run-supervisor --test all head_request`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: the test of step 1 green; main moved with no conflict; conflict in
the own file solved by an edit and a save; a kill at each step, with an edit before the next save; a rotation with the
conflict open, then the successor's save; a new second file named in a save during a merge; origin unreachable; a second worktree and the main checkout untouched;
`.fgos` files on main merged, never deleted.

## Rollback
Revert. An open merge is ended first (`plan.md`, Risks and rollback).
