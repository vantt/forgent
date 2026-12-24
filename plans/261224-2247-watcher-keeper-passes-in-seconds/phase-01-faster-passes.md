# Time the passes and read shared facts once

## Inputs

`plan.md`; `docs/platform/supervision/spec.md` section 1.3; `docs/platform/observe/spec.md`.

## Files

The footprint of `plan.md`. Rebase over the branches that change observe store locking and the keeper's disk tending.

## Steps

1. Time every step of the tick and the keeper run.
2. Name the slow steps on a copy of real data.
3. Read shared history, observe sources and keeper budget facts once per pass.
4. Bound the claim sweep's lock wait; add the arrived-record entry.
5. Keep record files per day and offer folding of the old ones.

## Verify

`cargo test -p fgos-supervision -p fgos-observe -p fgos-event-store -p fgos`, `cargo fmt --all --check`.
