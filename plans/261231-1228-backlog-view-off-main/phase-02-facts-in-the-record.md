# Text and widens as facts of the record

Capability: `code:implement`. Decisions D2, D5. Criterion 11 of [plan.md](plan.md). Pure model work: no command, no file.

## Inputs

- `packages/work-item/rust/src/model/event.rs`, `view.rs` (`apply_converging`, `apply`, `version`), `kept.rs` (`apply_kept`, `view_from_rows`).
- `packages/work-item/contracts/work-item-events.v1.json`, `work-item-event-streams.v1.json` (its `folds`).
- `apps/fgos/src/wiring/kept_rules.rs`: `rule_version`, `work_item`, `rules`.

## Files it may write

The footprint of phase 2 in `plan.md`; the new module is `model/text.rs` with `tests/model/text.rs`.

## Steps

1. Events: `Created.text {why, doneWhen, notes}`; `FactsSet.text` (a map of section to `{now, was}`) and `FactsSet.noteAppend`; `ArtifactHostSet.widen {op: add|withdraw, phase, paths, reason}`. All optional and absent when unset. No new kind. Update the
   schema and its `anyOf`.
2. `text.rs`: the three sections; lowering `# ` at a line start outside a fenced block to `## ` and saying how many were lowered; splitting an old file body into sections (a section that is not one of the three goes to the end of the notes as `## <title>`); joining
   them back into a body.
3. Fold: a section change follows the version chain like any fact. A `noteAppend` on a stale version adds its text and leaves the version alone; on the current version it is an ordinary accepted event. A key already seen adds nothing; the keys of stale appends
   are remembered too. The order of notes is the store's order, so both machines read the same text.
4. History: the previous texts of a section can be listed from the events (`was`, who, when).
5. Widens: the fold keeps the live widens of a plan's phases (adds minus withdrawals) on the artifact.
6. Kept rows: a second fold `text` of `project:work-item`, one row per item, declared in the streams contract; the `view` fold holds no text, and its rule version goes up only for the widens.
7. Skew proof: copy the event structs of `base` into a test-only module, fold one stream with the new fields through both models and compare versions, statuses, links and claims. Include a stale append and a widen.

## Verify

```bash
cargo test -p fgos-work-item
cargo test -p fgos --lib kept_rules
fgos coding test run --base <branch point>
```

Pass: all green, and neither filter selects 0 tests. A reviewer names the line whose removal turns the stale-append test and the skew test red.

## Rollback

Revert the phase's commits; nothing writes the new fields yet.
