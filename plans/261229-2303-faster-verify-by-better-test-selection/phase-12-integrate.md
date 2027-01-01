# Phase 12: integrate, document, hand over the follow-up

Capability: `code:implement`. Implements D4, D10, D15. Criteria 9, 10, 12, 18 to 20 (hand-over).

## Inputs

- The plan branch with every phase merged. Plan, "The follow-up, after activation".

## Files

As in the phase table.

## Steps

1. `sample_projects_`: three fixture projects run through the built binary from unit to release: Rust with its own moments,
   Node with other limits, the declared adapter alone. Two verifies at once stay under the ceiling.
2. Write `reports/config-after-activation.yaml` with the exact configuration of follow-up step 2, with
   `verify.tests.rust.untraced` from phase 3. A fixture project whose main
   checkout holds it proves it: a unit in a sandbox-like read-only main checkout, a phase, a land, and a release with a red
   check that must fail.
3. Doctrine: `domains/coding/AGENTS.md`, the verification units, the worker contract, the delivery skill and `verify-setup.md`
   describe the moments, who fixes a red, and that a project may still use the old names, and that a check of
   the project's own must write the report to be compared with the branch point (a plain `cargo test` no longer is). When to call verify stays there,
   not in code.
4. Specs, each through the documentation write door (rule `doc-writer-door`): component-authority rules 17 to 19 with their
   history, run-supervisor on D-ADR0104 (amended by D15 of ds-manamp7ukt), packaging-distribution on the new keys and
   tools, the how-to page, the reading map.
5. Changelog fragment, which also says that last point. Run `verify.regenerate.run` and commit what it changed.
6. Run the pre-land verify with the active release, which also proves that it reads the new files. Land the plan branch.
7. Close: open the follow-up row with steps 1 to 3, a second row for step 4 that becomes a plan of its own, and the row for the Node tests that start `fgos` (A5) with its measured
   share. The closing report names criteria 9 and 18 to 20 as the live part and tells the owner that
   removing the old forms is a small code change.

## Verification

`cargo test -p fgos-coding --test all sample_projects`, then `fgos coding verify --base main --worktree <plan-branch
worktree>`. Pass: verify answers `passed`.

## Rollback

Revert the phase merge, later phases first.

## Known gaps at integration (recorded, not fixed here)

- A declared adapter whose command is a shell composite can make a new failure read as inherited.
- Red results stored for the branch point do not carry the environment they were read in.
- `before-release` without `--base`, inside a release, compares with the last released commit.
- `domains/coding/rust/src/verify.rs` judges a check that exits 0 with a report it cannot read as passed.
- A Rust project whose package sits at the workspace root has no source prefix, so a change under `src/` selects no test and verify can pass saying no test ran. The same on main.
- A lead's ticket forwards `base` and `moment` only, so `verify --dirty` cannot be called through one.
- The project's `release.checks` proposed in `reports/config-after-activation.yaml` go through verify, which needs a clean tree: a check that rewrites a tracked file in the release checkout gives `verify-tree-changed`.

