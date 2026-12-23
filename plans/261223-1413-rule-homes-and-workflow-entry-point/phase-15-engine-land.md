# Phase 15: Land the engine first

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 3, 13, 16, 17 and 14 merged.
- `domains/coding/AGENTS.md`, pre-land verification; `verify.regenerate` in `.fgos/config.yaml`.

Why this land is separate: in this repository the workflows of the main checkout win over those of the active release
(`packages/workflow/rust/src/definition/catalog.rs`). Today's binary reads the YAML itself, and one file it refuses stops every workflow
from loading. So the binary must know a name before a file on main uses it. The compiled form limits a later mistake to one workflow, but
only once a release with phase 16 is active. Everything in this land is readable both ways: the running binary drops
the unknown keys, and the new one still reads `exploring`.

## Files it may write

The footprint of phase 15 in `plan.md`.

## Steps

1. Refresh the branch, run `verify.regenerate.run`, commit what changed, then run `fgos coding verify --base main` in this seat.
2. Prove both directions. With the active `fgos`, from the worktree, a workflow of this branch loads (`fgos workflow propose` on a sample
   request, no dispatch). With the new code, a copy of today's main workflow files plus `proof` loads. Put both outputs in the commit body.
3. Changelog fragment, in what a user sees: an edited workflow file takes effect only after `fgos workflow compile`; `fgos workflow show`
   prints the one in force; a project's own workflow must declare `proof` on each activity that names an operation, and compile says where.
4. The lead runs the closing gate and lands, then raises `coordination-help` for the release of the host steps in `plan.md`.

## Verify

The verify of step 1, then `fgos release check --worktree <path>`: green, `noNewRed` true.

## Rollback

`git revert` of the land, after the check for stored `shape` values (plan.md, Risks). Not possible alone once phase 9 has landed.
