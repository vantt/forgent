# Phase 2: Ticket progress door, short-frame confined wait, unit run id at start

Parked: branch land-and-run-fail-early-visible/p02 (16f8327ce4) is reviewed and ready, but its land gate fails on trunk red apps/fgos/tests/questions_head.rs:852 from dee0cfb63d; land it once that test is green on main; lifts: plans/261213-0816-stop-self-congestion

Status: ready. Capability: code:implement. Criteria: 1 (confined half), 2 (writer half).

## Inputs
- `plan.md` "Decisions taken in planning": Longer waits by short frames; Progress is a sidecar (the file shape);
  `unitRunId` at run start.
- `packages/run-supervisor/rust/src/head_request_names.rs` (`HEAD_TICKET_ENV`), `head_request.rs` (`VERB_TIMEOUT`,
  `settle_dead_tickets`, read only), `head_client.rs` (`REPLY_TIMEOUT`, read only).
- `apps/fgos/src/wiring/supervision.rs`: `send_confined`, `confined_request`, `retry_busy` and their tests (~:5260-5360,
  tests ~:5830).
- `apps/fgos/src/wiring/unit_run_host/host.rs`: `acquire_unit_control` (~:355).
- `packages/durable-file` (`replace_durably`): the atomic write door to reuse.

## Footprint
- `packages/run-supervisor/rust/src/ticket_progress.rs` (new), `packages/run-supervisor/rust/src/head_request_names.rs`,
  `packages/run-supervisor/rust/src/lib.rs`, `apps/fgos/src/wiring/supervision.rs`,
  `apps/fgos/src/wiring/unit_run_host/host.rs`

## Steps
1. Impact: `send_confined`, `confined_request`, `acquire_unit_control` (GitNexus when full; `rg` cross-check).
2. In `head_request_names.rs` add `HEAD_TICKET_PROGRESS_ENV = "FGOS_HEAD_TICKET_PROGRESS"` beside `HEAD_TICKET_ENV`.
3. New module `ticket_progress` (declared in `lib.rs`): `pub fn record(fields: &serde_json::Map<String, Value>)` reads
  the env path; absent or empty env is a no-op. It reads the current object (missing or unreadable means empty),
  merges the given keys, sets `at` to now and `since` to now when `phase` changes, and replaces the file through
  `fgos_durable_file::replace_durably`. Never fails its caller: every error is swallowed (a side channel). Accept only
  the keys of the plan's shape (`phase`, `gate`, `attempt`, `unitRunId`); others are dropped. Inline `#[cfg(test)]`
  tests: merge keeps earlier keys, a phase change moves `since`, an unset env writes nothing, an unknown key is dropped.
4. `acquire_unit_control` in `host.rs`: after control is acquired, call `ticket_progress::record` with `unitRunId`.
5. `send_confined`: for verb `request result` with an `id` and `wait > 0`, loop: frame wait = min(10, remaining),
  total capped at 110 s; send the frame through `confined_request`; when the reply's `state` is not `running` or the
  time is used, print the reply as today; otherwise print to stderr the reply's `status` string when present, else
  `fgos: ticket <id> running <elapsed>`, and loop. `--wait 0` and the list form keep one frame. No other verb changes.
6. Test in the `mod tests` of `supervision.rs`, named
  `a_confined_request_result_waits_in_short_frames_and_prints_a_status_line_per_frame`: a fake request socket that
  answers `running` (with and without `status`) records frame args; with an injected clock or a short total it asserts
  each frame's `wait` is at most 10, one stderr line per running frame, the final reply printed once, and that
  `--wait 0` sends exactly one frame. Factor the loop as a function over a `FnMut` frame sender and a clock so the test
  needs no real socket if simpler; the wiring keeps one call site.

## Verify
`cargo test -p fgos-run-supervisor --lib ticket_progress` and
`cargo test -p fgos --bin fgos wiring::supervision::tests::a_confined_request_result` pass;
`cargo clippy -p fgos-run-supervisor -p fgos -- -D warnings` is clean.

## Rollback
`git revert` the phase commit: the client returns to one frame per call, and no host verb writes progress.
