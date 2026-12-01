# Phase 1: Linux process facts through one door

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-3edh5bpeet`, `p-5zazr53vd2`, `p-fdw5nlu3ev`,
`p-yahseaukly` (Linux and facts sites).

## Inputs

- `plan.md` Outcome 1, criterion 1.
- The four rows under `plans/backlog/` (their Why and Done-when).
- `packages/process/rust/src/facts.rs`: `ScanFilter.env_keys` (642), `scan` (686), `StartTime` (519) and its
  `Display`, the raw start-time site near 791.
- `packages/process/rust/src/platform/linux.rs`: the `env_keys` filter (654-660), `EXEC_SETTLE` (683),
  `read_settled` (695), raw start-time sites (101, 112).
- `packages/process/rust/src/containment/linux.rs`: `environment_marked` and its `/proc/{pid}/environ` read (about
  543-560), the raw start time (about 454-461), `INFO_POLL` (35), `read_child_pid` (613-627).
- Owning proofs: `packages/process/rust/tests/containment_bwrap.rs` (the caller-killed-before-report case),
  `packages/process/rust/tests/judge_vectors.rs`.

## Files it may write

`packages/process/rust/src/containment/linux.rs`, `packages/process/rust/src/platform/linux.rs`,
`packages/process/rust/src/facts.rs`, `packages/process/rust/tests/containment_bwrap.rs`,
`packages/process/rust/tests/judge_vectors.rs`, and its report under `reports/`.

## Steps

1. Survivor scan: make `environment_marked` call `facts::scan` with `env_keys = [name]` and filter the views by
   value. Delete its own `/proc` read.
2. Settle deadline: compute one deadline per `scan` call and pass it to `read_settled`, or retry the empty ones in
   one second pass after the full pass. Pick whichever keeps `read_settled` simpler, and say which in the report.
   Add a unit proof in `platform/linux.rs` showing that many empty-argv entries cost at most one settle window.
3. Gate pid: replace the `INFO_POLL` sleep loop in `read_child_pid` with a wait on a wake (`poll(2)` on the info
   pipe, or a pidfd of bwrap). Keep the same timeout and the same error text, `bwrap ended without reporting a gate
   pid`.
4. Start time: format every Linux and facts site through `StartTime` (construct the variant, use `Display`). Add one
   vector to `judge_vectors.rs` that owns the string form.

## Verify

`cargo test -p fgos-process --test containment_bwrap --test judge_vectors` and `cargo test -p fgos-process --lib`
pass. `rg -n '/environ' packages --glob '*.rs'` finds reads only in `platform/linux.rs`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit. No state outside the repository.
