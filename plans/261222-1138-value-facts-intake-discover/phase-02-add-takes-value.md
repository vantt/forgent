# Phase 2: backlog add takes value

Let `fgos backlog add` record the row and its value facts in one write (decision D7).

## Inputs

- `apps/fgos/src/wiring/backlog_door.rs`: `NewRow` (about line 145), `add` (about line 314), and `set` (about lines 419 to 665) which already pushes a facts event and checks it with `check_value_facts`.
- `packages/work-item/rust/src/model/value.rs`: `ValueFacts`, `Fact {value, evidence, source}`, `SOURCES` (`set`, `decide`), `check_value_facts`.
- `packages/work-item/contracts/backlog-door.v1.json` (verb `add`, its arguments and description) and `packages/host-runtime/contracts/command-manifest.json` (the same verb's help).
- `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_door_schema.rs`.

## Files this phase may write

`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_checkpoint.rs`, `apps/fgos/tests/backlog_door_schema.rs`, `packages/work-item/contracts/backlog-door.v1.json`, `packages/work-item/contracts/work-item-refusals.v1.json`, `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Search for an existing path that records a row with facts (`rg -n "FactsSet|check_value_facts" apps packages`) and reuse it; say in the commit what was reused.
2. Add an optional `value` object to the add input (`read_row_text` in `portfolio.rs` about lines 1699 to 1768 accepts only the listed fields today; thread `value` through `NewBacklogRow` (built in `portfolio.rs` about line 2150 and in `tests/backlog_door.rs`) and `NewRow` (built in `backlog_host.rs` about line 372 and in `tests/backlog_checkpoint.rs`)). The row's domain is not part of it: `{mission?, tier?, effort?, risk?}`, each `{value, evidence}`; the source of every fact written this way is `set`.
3. In `add`, after the created event and under the same lock hold (`add_row` already holds the record lock around the record step), push the same facts event `set` pushes when `value` is present and non-empty, built with `self.envelope(.., part 1)` the way `append_all` numbers parts, after `check_value_facts` with the new row's work type. A refused fact refuses the whole add (no row without its facts).
4. Keep the near-duplicate search and every existing refusal code unchanged.
5. Add `add` to the `verbs` of the three `value-fact-*` codes in `work-item-refusals.v1.json` and to the refusals of `add` in the contract. Describe the block in the contract (argument list and description) and in the help manifest text of `add`, both in this change, word for word the same where the schema test compares them.
6. Tests in the file that owns `add`: a row with a full block shows all four facts; a row with one fact shows only that fact; an unknown value and an empty evidence are refused with the value-fact codes and create no row; an add without the block is unchanged.

## Verify

`cargo test -p fgos --test all backlog_door` and `cargo test -p fgos --test all backlog_door_schema` green; then `fgos coding test run --base <branch point>` green; the schema test's difference on the `add` description (a known trunk red, see backlog row p-gi4nvg63nf) is not made worse: compare against the branch point.

## Rollback

`git revert` of the phase commit; rows created with the block keep their facts as ordinary events.
