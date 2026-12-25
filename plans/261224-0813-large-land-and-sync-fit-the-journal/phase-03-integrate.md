# Phase 3: Integrate and close

Run budget: the writing runs approved earlier are used up. On 2026-12-25 the owner approved one more case of at most 5
dispatches, 3 of them writing (q-g37sbnq2g7, option A): one to merge main, two in reserve for a fix or another merge if
main moves again. If all three are used and main still moves, stop and ask again. The brief of the first run is
`slices-phase-03-merge-again.json`.

Capability: code:test. Criterion: 7, on the combined tree.

## Inputs

- `plan.md` of this directory, and the plan branch with phases 1 and 2 merged.
- `domains/coding/AGENTS.md`, "Pre-land verification". `changelog.d/README.md`.

## Files

- `docs/platform/git/spec.md` (only to resolve the merge of main)
- the two copies of `land-refusals.md` under `.agents/` and `plugins/` (generated)
- `changelog.d/261224-0813-large-land-and-sync-fit-the-journal.md` (new)

## Steps

1. Write the changelog fragment: one `- Fixed:` bullet on large lands and syncs, one `- Changed:` bullet on the delivered
   answer with a warning.
2. Rebase onto the target, then run `verify.regenerate.run` from `.fgos/config.yaml`. The mutation census
   is no longer a file: main deleted it in `d4f6a66f74` and computes it when it is checked.
3. Run the verification below, then the closing gate, then land.

## Verify

- `cargo test -p fgos-git -p fgos-land` passes on the combined tree.
- `fgos coding verify --base <target>` passes. If the lead has no grant for it, the lead runs each entry of
  `verify.checks` and names in its report what it could not run.
- `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

`git revert` of the land, as in `plan.md`.
