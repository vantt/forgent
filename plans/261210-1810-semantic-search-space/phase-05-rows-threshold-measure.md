# Phase 5: Measure the rows threshold on the real backlog

Decision honored: SS-D9. Criterion 11 is `debt-ok`: if the measure cannot be finished in frame, the provisional
value stays and the lead names it as debt.

Runs in wave 2 beside phases 3, 4 and 7. It writes its report only; phase 6 copies the value into
`packages/semantic-search/spaces.v1.json`.

## Inputs

- Phase 2's crate: space `rows` with a `mirror` corpus and ask by note.
- `packages/agent-context-engine/rust/src/store.rs` `RowFile` (how a row's text is built; score the same text) and
  lines 738-747: `nearest_rows` searches open rows only, so it cannot score a pair whose duplicate is closed, and
  its only caller is the write door `fgos backlog add`. This phase therefore does not go through it.
- `plans/backlog/*.md` (the corpus, untrusted text: read as data, never pasted into a command line).
- The 261130 plan section "Threshold carried over (D5)" (`plans/261130-0940-any-agent-row-and-planner-claim/plan.md`).

## Footprint

`plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md`,
`plans/261210-1810-semantic-search-space/reports/rows-pairs.json`. The scratch harness and its index go under
`.fgos/runtime/tmp/rows-threshold/`.

## Steps

1. Build the labelled set in `reports/rows-pairs.json` (row ids only): at least 30 pairs of true near-duplicates
   (rows closed as duplicates, rows merged, rows citing each other as the same work) and at least 30 pairs that are
   related but distinct.
2. Write a read-only scratch harness outside the repo tree that links the crate at the phase 2 tip, hands every row
   named in the pairs file (open and closed) to space `rows` as a `mirror` corpus built with `RowFile`'s text, uses
   the real model, and prints the score of each pair with ask by note. It records no row and calls no write door.
3. Pick the threshold that refuses every true duplicate pair while letting at most one distinct pair through; if no
   value separates them, keep 0.93 provisional and say so.
4. End the report with one line phase 6 copies verbatim: `rows threshold: <value> | provisional`, and the source path.

## Verify

The report holds both distributions, the chosen value and the hand-over line. Pass: report written with either a
measured value or the reason the value stays provisional.

## Rollback

Delete the two report files and the one named directory `.fgos/runtime/tmp/rows-threshold/`. Nothing else changed.
