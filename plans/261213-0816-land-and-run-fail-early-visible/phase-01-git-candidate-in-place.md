# Phase 1: Git: one gate candidate updated in place; read-only dirty-overlap check

Status: ready. Capability: code:implement. Criteria: 13 (Git half), 16 (enabler).

## Inputs
- `plan.md` sections "Decisions taken in planning" (One candidate; Early refusal by the same checks).
- `packages/git/rust/src/land.rs`: `GateCandidate` (~:229), its `Drop`, `build_candidate` (~:875), `gate_candidate`
  (~:997), `prepare_land` and its dirty-overlap check (`dirty_overlap` ~:65, used ~:523 and ~:537).
- `packages/git/rust/tests/land.rs`: the existing `gate_candidate_*` tests and how a fixture repo with a dirty main
  checkout is built.
- `docs/platform/git/spec.md` (Land, gate candidate) — read only; phase 9 writes the spec.

## Footprint
- `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`

## Steps
1. `fgos dispatch decide --for impact-analysis --json`; when full, GitNexus `impact` upstream on `gate_candidate`,
   `build_candidate`, `prepare_land`; cross-check callers with `rg -n "gate_candidate|prepare_land" packages apps`.
   Record the blast radius in the commit message body (no plan ids in code or test names).
2. Add `GateCandidate::apply_files(&mut self, files: &[LandFile]) -> Result<()>`: write each file (a `None` body
   deletes) into the candidate's own worktree through the same path the builder uses for declared files, then make the
   candidate commit and tree again with the existing builder code, updating `candidate` and `tree`. No new worktree,
   no WAL chain, the owner record unchanged. Refuse a path that escapes the worktree or crosses a symlink exactly as
   the builder does today.
3. Factor the dirty-overlap rule of `prepare_land` into one read-only function on the driver,
   `main_checkout_overlap(repo, paths) -> Result<Option<String>>` (the first dirty main-checkout path the land would
   write), and make `prepare_land` call it (same refusal, same code `main-checkout-dirty-overlap`). It takes no merge
   slot and writes nothing.
4. Tests in `packages/git/rust/tests/land.rs`, each with a comment saying why no existing test proves it:
   - `gate_candidate_apply_files_rewrites_the_same_checkout`: build a candidate, apply two files (one change, one
     delete); same worktree path, a new candidate tree that contains exactly those changes, no second directory under
     `.fgos/runtime/git-candidates`, nothing left after drop.
   - `main_checkout_overlap_names_the_dirty_path_without_the_slot`: with the merge slot held by another writer, the
     function names the dirty path; with a clean checkout it answers `None`. The existing `prepare_land` dirty-overlap
     test keeps owning the slotted refusal.

## Verify
`cargo test -p fgos-git --test land gate_candidate` and `cargo test -p fgos-git --test land main_checkout_overlap`
pass; `cargo clippy -p fgos-git -- -D warnings` is clean.

## Rollback
`git revert` the phase commit; `prepare_land` returns to its inline check and no caller uses `apply_files` yet.
