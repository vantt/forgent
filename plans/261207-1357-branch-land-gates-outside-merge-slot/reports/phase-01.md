# Phase 1 report: unslotted gate candidate on the Git Land port

## Change
- `packages/git/rust/src/land.rs`: the candidate construction of `prepare_land` is now one private builder
  (`build_candidate`) taking the scope and the name of the lock it runs under; the shared request checks
  (`validate_land_request`) and tip checks (`require_mergeable_tips`) are factored out. `prepare_land` calls them
  under its slot, behaviour unchanged. New `GitDriver::gate_candidate(repo, req, writer, id) -> GateCandidate`:
  no merge slot, holds worktree-admin only while it builds, no WAL Land chain, directory
  `.fgos/runtime/git-candidates/gc-<digest>` (a Land's is named by its id), removed on drop (reset to target, then
  `remove_land_candidate` with ignored bytes discarded). Refuses `land-identical-tips`, `land-already-merged`,
  `land-conflict-aborted` like `prepare_land`.
- `packages/git/rust/tests/land.rs`: `gate_candidate_needs_no_slot_and_leaves_no_chain`,
  `gate_candidate_refuses_an_undeclared_conflict`.

## Blast radius
GitNexus was not queried; `rg` cross-check instead. `prepare_land` callers: `packages/supervision/rust/src/land.rs`,
`packages/execution/node-addon/src/git/land.rs`, and tests (`apps/fgos/tests/*`, `packages/git/rust/tests/*`).
`create_detached_worktree` is unchanged (callers: `land.rs`, `worktree.rs`, node-addon `worktree.rs`).
No signature or public contract changed; `gate_candidate` and `GateCandidate` are additions with no caller yet
(phase 2 wires the supervision land). Risk: low, the `prepare_land` body moved verbatim into the builder.

## Notes
- Drop removal is best effort. A gate that leaves untracked, non-ignored files in the worktree makes the removal
  refuse (`worktree-not-clean`) and the registered worktree stays for worktree recovery; phase 2 should run gates so
  their outputs are ignored files, or clean before drop.
- `cargo clippy -p fgos-git -- -D warnings` fails on an existing lint in `packages/holder-lock/rust/src/route.rs:604`
  (`needless_option_as_deref`), outside this phase's footprint; `fgos-git` itself adds no warning.
