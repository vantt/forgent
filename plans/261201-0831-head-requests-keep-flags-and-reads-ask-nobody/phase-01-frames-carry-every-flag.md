# Phase 1: Frames carry every flag or refuse it by name

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-hrdctochba` (merged `p-v5on3imj3d`).

## Inputs

- `plan.md` Outcome 1 and criteria 1-4.
- `apps/fgos/src/routing.rs`: `BUILT_FRAMES` (about lines 695-706), `confined_head_call_with_reader` (758-993), the
  `run` frame builder (872-883, copies only prompt, provider, capability, worktree, writes), the `session stop`
  builder (907-914, copies persona, name, reason), and the `flag_outside` refusal that `release run` uses (about
  line 922). Tests: `the_other_contract_verbs_map_their_words_and_flags` (about 1702-1738) and the table walk
  `every_row_of_every_persona_of_the_table_reaches_the_request_socket_in_its_policy_frame` (about 1580-1608) with
  `argv_of` (1496-1515).
- `src/session-host/head-request.mjs`: `exactKeys` (84-86), `secretaryRunArgv` (416-443), `runVerb` (445-472),
  `stopVerb` (611-631, already accepts `wakeAt`, `plan`, `phase`).
- `packages/run-supervisor/contracts/head-request.v1.json`: `run.args` (140-150), `session stop.args` (197-202).
- Host `fgos run` flags: `packages/execution/rust/src/run_request/mod.rs` (`--override` 258, `--effort` 262,
  `--timeout` 276, `--account` 292, `--plan` 341, `--phase` 348, `--sync` 411). `session stop` flags:
  `src/cli/command-registry.mjs` 2795-2812.
- Prior art for adding a frame flag: commit `316509a052` (`release check --worktree`) and its file set.

## Files it may write

`apps/fgos/src/routing.rs`, `src/session-host/head-request.mjs`, `test/session-host/head-request.test.mjs`,
`packages/run-supervisor/contracts/head-request.v1.json`, `packages/run-supervisor/rust/src/head_request.rs`,
`packages/run-supervisor/rust/tests/head_request.rs`.

## Steps

1. In `routing.rs`, give each framed verb one list of the flags its frame carries. For `run`: prompt, provider,
   capability, worktree, writes, sync, plan, phase, timeout, effort. For `session stop`: persona, name, reason,
   wake-at, plan, phase. Any other flag in the argv refuses before the socket call with
   `flag-not-forwarded:<flag>`, reusing the `flag_outside` path (one door, no second refusal helper). For `run`,
   `--override` and `--account` refuse with the same code and a message that the owner runs that argv from their
   own shell.
2. Add the new keys to `head-request.v1.json` (`run.args`, `session stop.args`) and to the Node `exactKeys` lists in
   `runVerb` (lead branch and `secretaryRunArgv`) so the host turns them back into argv (`--sync <ref>`,
   `--plan`, `--phase`, `--timeout`, `--effort`). `stopVerb` needs no change. Keep `secretaryRunArgv`'s `tier`
   override as is.
3. If `head_request.rs` validates frame keys against the contract, update it there; otherwise leave it.
4. Extend the table walk: for every row whose route builds a frame, feed every flag the host verb accepts and assert
   each is either in the frame or refused `flag-not-forwarded:<flag>`. Extend
   `the_other_contract_verbs_map_their_words_and_flags` for the new `run` and `stop` keys. Extend
   `test/session-host/head-request.test.mjs` (`run` argv checks near 460 and 545) so the host argv carries the new
   flags, and `packages/run-supervisor/rust/tests/head_request.rs` with one case: `run "<p>" --override claude
   --sync main` is refused naming `--override` and no ticket file is written. Name each test by behaviour.

## Verify

`cargo test -p fgos routing`, `cargo test -p fgos-run-supervisor --test head_request` and
`node --test test/session-host/head-request.test.mjs` pass. Pass condition: criteria 1-4 hold.

## Rollback

Revert the phase's merge commit; the old frames drop flags again, nothing persisted changes shape.
