# Phase 1: Branch land dirty scope is its own diff; the marker is kept

Capability: `code:implement`. Acceptance criteria 1 and 3 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome items 1 and 2).
- `packages/supervision/rust/src/land.rs`: the branch land's `LandRequest` construction
  (`footprint: command.footprint.clone()`, near the `prepare_land` call), the footprint judge in `land_branch`
  (`land-outside-footprint`, which stays), `require_footprint_unchanged`, `require_host_unchanged` and their call
  site (`.then(|| self.require_footprint_unchanged(tip, &commit))`, `Some(self.require_host_unchanged(...))`).
- `packages/git/rust/src/land.rs` `land_gate` (read only): dirty scope = commit diff plus `req.footprint`.
- `packages/supervision/rust/tests/land.rs`: `an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint`,
  `a_git_refusal_passes_through_with_its_own_code`, the host-change tests.
- Backlog rows p-5nma4otpmf and p-eldzmhlkl5 (the owner's direction (a) and its two guards).

## Files it may write

- `packages/supervision/rust/src/land.rs`
- `packages/supervision/rust/tests/land.rs`

## Steps

1. In the branch land, build `LandRequest` with `footprint: None`, so git's dirty scope is the commit diff
   (target tip to candidate) alone. The plan footprint keeps its one job, judging what the branch carries
   (`land-outside-footprint`). Update the doc comment on `LandCommand.footprint` to say so. Check the paths land
   builds its request the same way (it already passes its own files); change it only if it also widens.
2. Extend the owning test `an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint`
   (do not add a sibling): the footprint is a plan-dir glob (`plans/p/**` plus the written file), the main
   checkout holds an untracked `plans/p/reports/note.md` and a modified tracked file under `plans/p/` that the
   branch does not write; the land publishes and both files keep their bytes. `a_git_refusal_passes_through_with_its_own_code`
   keeps proving that a dirty path the branch writes is still refused `main-checkout-dirty-overlap`.
3. Add the marker guard beside `require_host_unchanged`, reading frontmatter with the same helpers
   (`string_key_in`): for every changed `plans/<name>/plan.md` whose trunk bytes carry `contract: plan-v1`, the
   committed bytes must carry it too (a deletion stays the footprint guard's business). Refusal code
   `plan-contract-marker-removed`, detail naming the file. Call it on every land that calls
   `require_host_unchanged`, and on the branch land's changed plan files the same way (the branch land's commit
   against its target tip).
4. One test for the guard in `packages/supervision/rust/tests/land.rs`, named for the behaviour ("a land that
   drops the plan-v1 marker from a plan is refused"), with a positive case in the same test: a legacy plan's
   `status` edit through a paths land publishes. Say in the test comment why no existing test proves it (the
   guard is new).
5. `cargo fmt -p fgos-supervision`, `cargo clippy -p fgos-supervision --all-targets -- -D warnings`.

## Verification

`cargo test -p fgos-supervision --test land` passes. Pass condition: the extended dirty test, the new marker
test and every existing land test green.

## Rollback

Revert the phase's squash commit; the branch land again sends its plan footprint as dirty scope and no marker
guard exists.
