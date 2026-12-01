# Phase 2 verdicts: read rows

Each row was marked `read: true` only after its host handler (`apps/fgos/src/wiring/supervision.rs`) was read.

| verb | handler | writes state? | marked read |
|---|---|---|---|
| `supervisor queue` | `Verb::Queue` (about line 3914): `open_queue` then `supervisor::queue`, which lists unhandled events (`Drain::unhandled`). It runs under `SUPERVISOR_READ_OPERATION_ID`. | no event or file write. `open_queue` opens the event-store clone, as every reader does. | yes |
| `supervisor plans` | `Verb::Plans` (about line 3848): reads the trunk tree through git and the Identity holders, builds a view. It runs under `SUPERVISOR_READ_OPERATION_ID`. | no | yes |
| `slots` | `run_slots` (line 3397): reads `workerSlots.ceiling` and `lanes::snapshot`. It runs under `SLOTS_OPERATION_ID` (`slots.read`). | no | yes |
| `session read` | `read_session` (line 3590): `read_recent` of a pane. It runs under `SUPERVISOR_READ_OPERATION_ID`. | no | yes |

## Behaviour

- `decide` (`permissions.rs`): when the caller's persona has no matching row and `route_of` (longest row over all personas)
  is a read row, the verdict is `Deny` with no row. Every other no-row argv is still `Ask`.
- Forwarder: `plan` refuses it with the reason `read-not-granted: ...`, so it never reaches `ask_owner`. `can_i` reports the same reason.
- Wire code: the refusal travels as `argv-not-allowed`, with the reason `read-not-granted` in `detail`. A new wire code would
  need `packages/run-supervisor/contracts/head-request.v1.json` and its exact-codes test
  (`head_request.rs` `the_contract_names_exactly_the_refusal_codes...`) edited. Both are outside this phase's write scope.
- Side effect to know: `read: true` also lets a rotation successor use these verbs before it holds the role. That is what
  the flag means; the test of the rotation read set is updated to the new set.

## Verify

- `cargo test -p fgos-session-host --test permissions`: 17 passed.
- `cargo test -p fgos-session-host --test forwarder`: 27 passed.
- Extra check, `cargo test -p fgos-run-supervisor --test head_request`: 76 passed, 2 failed. Both failures need a prebuilt
  `fgos` host binary (`cargo build -p fgos --bin fgos`) that is absent from the target dir. They are environmental and not
  caused by this change.
