# Phase 01: Wake and keeper failures keep their cause

Rows: p-7km3tedgez (start refusal cause), p-5lzbe67n7y (keeper mail refused sender-share-full). Capability:
`code:implement`.

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `HostStart::start`, `refusal_code_of` and its test (the `cases` table),
  `WakeInProcess::wake`, `Verb::Wake` (`data["code"]`), and the keeper players' `wake` (the mailbox send).
- `packages/supervision/rust/src/wake.rs`: `WakeOutcome::StartFailed`, `WakeSpan.error`, `run_keeper` (the
  `ports.players.wake(d, need)?` line), and the `keeper-failed:<subject>:<code>` raise in `wake()`.
- `packages/mailbox/rust/core/src/policy.rs` (read only): `Refusal::SenderShareFull`, code `sender-share-full`.
- Row evidence: 71 start-failed/start-refused against 12 started on 2026-12-17; events feb32d6f99e3105c and
  4e4a7b2498dc347e on 2026-12-19.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`changelog.d/261220-1401-wake-failures-keep-their-cause.md`.

## Steps

1. `refusal_code_of` returns the code followed by the message when one exists: the JSON answer's `message` (or
   `why`), else the stderr detail after `fgos: <code>: `, as `<code>: <message>`, the message trimmed to one line
   and bounded (about 200 characters). With no message the answer is unchanged. Extend its test table.
2. Find every reader of `StartFailed`, `WakeSpan.error` and the `code` of `supervisor wake --json` (`rg`) and keep
   them matching on the code prefix; the `fast_lane` `start-failed:{why}` path is unchanged.
3. In `run_keeper`, a `players.wake` error whose code is `sender-share-full` records a `Hold` decision for that
   record with reason `mail-full:<recipient>` (history records it once, as other holds) and the pass goes on; any
   other error still fails the pass as today. Decide in the players adapter whether the error string carries the
   code; if it does not, make it carry it there.
4. Tests: (a) the `refusal_code_of` table gains a JSON message case and a stderr detail case; (b) in
   `tests/wake.rs`, a keeper whose wake port refuses `sender-share-full` for one record records the hold, still
   decides the next record, and raises no `keeper-failed` event; a second refusal of another code still raises.
5. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos-supervision --test wake` and `cargo test -p fgos --bin fgos supervision` pass;
`fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
