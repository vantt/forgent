# Text and widens as facts of the record

Capability: `code:implement`. Decisions D2, D5. Criterion 11 of [plan.md](plan.md). Pure model work: no command, no file.

## Inputs

- `packages/work-item/rust/src/model/event.rs`, `view.rs` (`apply_converging`, `apply`, `version`), `kept.rs` (`apply_kept`, `view_from_rows`).
- `packages/work-item/contracts/work-item-events.v1.json`, `work-item-event-streams.v1.json` (its `folds`).
- `apps/fgos/src/wiring/kept_rules.rs`: `rule_version`, `work_item`, `rules`.

## Files it may write

The footprint of phase 2 in `plan.md`; the new module is `model/text.rs` with `tests/model/text.rs`.

## Steps

1. Events: `Created.text {why, doneWhen, notes}`; `FactsSet.text` (a map of section to `{now, was}`) and `FactsSet.noteAppend`; `ArtifactHostSet.widen {op: add|withdraw, phase, paths, reason}`. All optional and absent when unset. No new kind. The structs have no `Default`, so the literals in `backlog_door.rs` and in the tests of the footprint need the new fields; change nothing else there. Update the
   schema and its `anyOf`.
2. `text.rs`: the three sections; lowering `# ` at a line start outside a fenced block to `## ` and saying how many were lowered; splitting an old file body into sections (a section that is not one of the three stays where it is, as `## <title>` at the end of the section before it, so the order of the text never changes); joining
   them back into a body.
3. Fold: a section change follows the version chain like any fact; one that lost is kept as "not applied" with its writer and time. A `noteAppend` and a text copy (`text` marked `copied`) carry the fixed base `never`: they always apply and never move the version. A copy
   applies only where the row has no text yet. `never` is refused as a caller's `--key`, because a version is the last key. A key already seen adds nothing, and these keys are kept in the rows of the fold although the version did not move (`kept.rs` writes the key row only when the version moves). The order of notes is the store's order, so both machines read the same text. A notes change removes exactly the appends it names in `seen` (their keys; `TextRow::note_keys` gives a writer the list, absent when none) and keeps every other one after the new text; with no list it keeps them all, because a repeated note is better than a lost one. Notes are never matched by their text.
4. History: the previous texts of a section can be listed from the events (`was`, who, when).
5. Widens: the fold keeps the live widens of a plan's phases (adds minus withdrawals) on the artifact.
6. Kept rows: a second fold `text` of `project:work-item`, one row per item with its own version chain and keys, declared in the streams contract; the `view` fold holds no text, and its rule version goes up only for the widens.
7. Skew proof: copy the event structs of `base` into a test-only module, fold one stream with the new fields through both models and compare versions, statuses, links and claims. Include an append, a copy and a widen. Fold the same stream event by event and from zero, in both arrival orders of two machines, and compare.

## Verify

```bash
cargo test -p fgos-work-item
cargo test -p fgos --bin fgos kept_rules
fgos coding test run --base <branch point>
```

Pass: all green, and neither filter selects 0 tests. A reviewer names the line whose removal turns the append test and the skew test red.

## Rollback

Revert the phase's commits; nothing writes the new fields yet.
