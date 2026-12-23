# Phase 2: Program-written questions and the dashboard

Capability: code:implement

## Inputs

- `plan.md`: Facts, Design choices (the JSON shape shared with phase 1), criteria 5 and 6.
- `packages/run-supervisor/rust/src/head_request.rs`: `Config` and where it is built from the envelope, and both
  `ask_owner` functions (the argv window and the release run).
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: `OwnerQuestion`, where it is built, and `owner_question_input`.
- `apps/fgos-gateway/web/src/screens/NeedsAnswer.tsx` and its test.

This phase does not need phase 1's code: the texts are valid under the old door, and the dashboard reads the JSON shape
fixed in `plan.md`.

## Files this phase may write

The phase 2 row of the phase table in `plan.md`. Not `mutation-census.v1.json`.

## Steps

1. Head socket: give `Config` the short name of its machine, from `fgos_identity::machine::read` on the state root and
   `machine::handle`. If the id cannot be read, the text says "the machine this question was asked on", which the
   question's own line names; the envelope's `writerId` holds no machine, so do not parse it. Set the field in the two
   `Config` literals of the tests.
2. The argv window's "Run it by hand" says the owner runs `fgos <argv>` on that machine, in the head's project directory.
   The release question's "Apply" option names the machine the command runs on.
3. Checkpoint: `OwnerQuestion` carries the machine's short name, set where it is built; the "take" option says to run
   `fgos backlog set` on that machine. Extend the assertion on `owner_question_input` in the existing test.
4. Extend the existing release-question test and the argv-window test in `tests/head_request.rs` to assert the machine name
   in the filed option.
5. Dashboard: add `machine` and `machineHandle` to `StoreQuestionRow.asker` and to `WorkGateRow`, as optional fields,
   because an older gateway binary does not send them. Show `asked on: <machineHandle>` in the row's summary line
   and on each gate, and nothing when it is absent. Test all three cases.
6. Update the row and gate descriptions in `fgos-gateway-api-v1.yaml` and the layout sketch in the S04 screen spec.

## Verify

`cargo test -p fgos-run-supervisor --test all head_request`, `cargo test -p fgos --test backlog_checkpoint`, `npm test` in
`apps/fgos-gateway/web`, then `fgos coding test run --base owner-questions-name-the-machine/plan`. Pass: all green.

## Rollback

Revert the phase commit; the texts and the screen return to what they were.
