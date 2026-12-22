# Phase 2: dispositions of the judge findings

Case `wf-run-1797920764850-eb5bd70b`, judge unit `unit-run-1797920857448-04520d3c` (clear, two open decisions). Input to the implement run.

| Finding | Disposition | What the worker does |
|---|---|---|
| Behaviour for unknown or malformed content inside `value` is not stated | accepted | An unknown key or a wrong shape is refused `input-invalid`; a missing or unknown value is refused with the unknown-value code `backlog set` uses; a missing or blank evidence with its evidence code. No row is created. |
| The created event and the facts event are two appends, not one atomic write (`apps/fgos/src/wiring/backlog_door.rs`, `append_all`) | accepted | Every check runs before the first write, both appends happen under one hold of the record lock, and the facts event is part 1 of the same key. If the second append still fails, the row stays and the refusal names its id, so the caller finishes with `fgos backlog set`. No rollback event and no new store mechanism. |

Criterion 1 ("one write", D7) is read as: one lock hold, one event batch under one key, and no row created by a refused input.
A test covers each refusal, including that no row and no pending file remain.

## Findings of validate-plan (unit-run-1797920955357-052d84c3)

All accepted unless marked; each is work inside the phase's own files.

| Finding | What the worker does |
|---|---|
| The view must be read again after the created event | Build the facts envelope (part 1, no base) from the refreshed view, and return the version of the last event. |
| The value-fact codes are not input refusals of `add` | Add them to `AddRefusal::is_input` in `portfolio.rs`. |
| The schema test must know the new refusal path | Add `(VALUE, "check_value_facts")` to the `add` paths in `backlog_door_schema.rs`. |
| Unknown input keys are dropped silently | An unknown key inside `value` is refused `input-invalid`. Unknown top-level keys keep today's behaviour (step 4). |
| Input facts need the source stamped | Convert `{value, evidence}` to a fact with source `set`; a caller-supplied `source` is an unknown key. |
| No batch append; the second append can fail | See the first table: checks first, one lock hold; the row and its pending file stay and the refusal names the id. |
| `value-fact-on-goal` cannot be reached from `add` | Do not list it for `add` if the code cannot return it. |
| The phase's note about a known trunk red on `add` is stale | The schema test must be green, with no allowance. |
| The `--input` help still says P1-P3 | rejected for this phase: not caused by it and not in its acceptance. |
