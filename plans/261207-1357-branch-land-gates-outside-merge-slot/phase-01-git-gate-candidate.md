# Phase 1: Unslotted gate candidate on the Git Land port

Status: ready. Capability: code:implement. Decision: D1 (ds-aj3jnoasai). Criteria: 1, 2 (enabler).

## Inputs
- `plan.md` "Prior art" and "Decisions taken in planning" (where the unslotted candidate lives).
- `packages/git/rust/src/land.rs` `prepare_land` (:418-880): slot acquisition (:510), candidate worktree under
  `.fgos/runtime/git-candidates` (:611-630), `materialize_committed_state`, `merge --no-commit --no-ff` (:640-725),
  conflict handling with declared `files`.
- `packages/git/rust/src/worktree.rs` `create_detached_worktree` (:796): takes `held` locks; read only.
- `packages/git/rust/tests/land.rs` (how a land fixture repo and a held merge slot are built).
- `docs/platform/git/spec.md` (Land, retained candidates).

## Footprint
- `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`

## Steps
1. Run GitNexus `impact` upstream on `prepare_land` and `create_detached_worktree`, with an `rg` cross-check of
   callers in `packages/` and `apps/`; record the blast radius in the phase report.
2. Factor the candidate construction of `prepare_land` (create the detached worktree at the target, materialize the
   target's committed state, merge the source with `--no-commit --no-ff`, apply declared `files` for conflicted
   paths, write the tree) into one private builder that takes the lock scope it runs under. `prepare_land` calls it
   under its held slot, unchanged in behaviour.
3. Add `GitDriver::gate_candidate(repo, req, writer, id)` returning a `GateCandidate` (worktree path, candidate tree
   and commit, target and source oids). It takes no merge slot, appends nothing publishable to the WAL (no Land
   chain, so nothing built there can be pushed or published), places its directory under the same
   `.fgos/runtime/git-candidates` parent with a name distinct from any Land candidate's, and removes the worktree and
   its directory on drop. It refuses the same request errors as `prepare_land` (`land-identical-tips`,
   `land-already-merged`, `land-conflict-aborted` for an undeclared conflict).
4. Tests in `packages/git/rust/tests/land.rs`:
   - `gate_candidate_needs_no_slot_and_leaves_no_chain`: built while a second writer holds the target's merge slot;
     the tree equals what `prepare_land` builds for the same request; after drop no worktree, directory or WAL chain
     remains.
   - `gate_candidate_refuses_an_undeclared_conflict`.
   Each names in a comment why no existing test proves it (no unslotted candidate existed).

## Verify
`cargo test -p fgos-git --test land` passes, and `cargo clippy -p fgos-git -- -D warnings` is clean.

## Rollback
`git revert` the phase commit; `prepare_land` returns to its inline construction.
