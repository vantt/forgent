# Phase 2: The owner's intent on an item

Capability: `code:implement`. Decisions: D14, D15. Criterion: 4, "an intent an agent sets by itself is not accepted".

## Inputs
- §6.4 of the discussion. `packages/work-item/rust/src/model/{event,item,view,kept,vocabulary}.rs`, `src/render/{item,diff}.rs`.
- `apps/fgos/src/wiring/backlog_door.rs` (how `ceiling` and `host` are set), `portfolio.rs` (`priority-owner-only`, `OWNER_PERSONA`).

## Files
As the phase table.

## Steps
1. Vocabulary: `discuss` reaches `shape`, `investigate` reaches `discover`, `plan` reaches `plan`. One list, in
   `work-item-vocabulary.v2.json`; phase 1 checks shapes, not words.
2. `FactsSet.intent`, optional and nullable like `host`: `{ word, by }`, `by` being `owner`. **No new event type**: an older release cannot
   read the record of a type it does not know. Time and writer are the event's own. Add it to the item, the fold, the kept rows and the
   event schema. If the kept view needs a new version to be rebuilt, raise it the way the last added field did.
3. `backlog set <row> --intent <word>`, and an empty value clears. It is refused `intent-owner-only` unless the caller is a person or passes
   the test the door already uses for a `P0` row. Reuse that test; do not write a second one. An address of a plan or discussion takes no
   intent. `plan` on a row without `Done when` is refused `intent-needs-done-when`: the planner's claim would refuse the row anyway.
4. In the same call, raise the ceiling to the word's stage when it is lower or absent; never lower it. The intent is written first. If the
   call dies in between, the router answers "stopped at its ceiling", and the same command again completes it.
5. Render it as a store-owned field (`intent: discuss`), readable by `backlog show`. A hand edit of the file does not set it: the reverse
   load refuses the field.
6. Permission table: the base head row `backlog set` refuses the flag `--intent`; the secretary gets a row without that. The shaper gets
   `identity mint discussion`, allow. No other persona changes.
7. Manifest, door contract, refusal list, spec.

## Verify
`cargo test -p fgos-work-item`, `cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos --test backlog_door`,
`cargo test -p fgos --test all backlog_door_schema`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: a person and the secretary write it; lead, planner, shaper,
supervisor and a plain agent are refused and nothing is written; the ceiling is raised, never lowered; an event with the field is read by
a struct without it; `identity mint discussion` is allowed for a shaper and `identity mint d-adr` still asks.

## Rollback
Revert. Events already written keep an ignored field.
