# Phase 6: The verbs that write: Area door and stamp

Capability: `code:implement`. Decisions: KD-D11, D16, D25. Criteria 13, 14.

## Inputs

- `catalog/area.rs` and `digest.rs` of phase 1; the wiring of phase 3.
- The owner question store (`packages/questions/rust`), and how `fgos coding authority declare` reads a decision of a settled discussion today.

## Files

The footprint of row 6.

## Steps

1. `fgos doc area add|remove|move` shows the new text and what is affected; `--apply` writes in the caller's checkout, each file by the durable write, target before source on a move.
2. Before it writes, the door checks that each component stands in exactly one Area afterwards. A state that is already wrong may be repaired, not made worse.
3. `add` and `remove` need `--approved-by`: an answered question or a decision of a settled discussion, looked up, and refused when it does not exist. `remove` refuses an Area that still lists anything.
4. `fgos doc stamp <view>` writes the digests of `basedOn` and refuses a section that does not exist.
5. Both run in a worker's worktree. Add no row to the head permission table.

## Verification

`cargo test -p fgos --test all doc_area`, the manifest drift tests, then `fgos coding test run --base <branch point>`.
Cases that must exist: a move killed after the first write, then run again; a move that changes no link and marks no View; an approval id that does not exist.

## Rollback

Revert the phase commit.
