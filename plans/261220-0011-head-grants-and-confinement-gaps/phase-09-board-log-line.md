# Phase 09: One board-log line from a confined head

Parked: mechanism question open; lifts: q-sykfwliuxq

Row: p-kh3wz44afb. Capability: `code:implement`.

## Inputs

- `apps/fgos/src/routing.rs` (`MAX_WRITE_INPUT_BYTES`, the `request-too-large` text), `packages/run-supervisor/rust/src/go_channel.rs`
  (`MAX_FRAME_BYTES` = 64 KiB; read only), `apps/fgos/src/wiring/head_session/`, `session_write_publish.rs`.
- `plans/261017-1313-fgos-platform-program-board/plan.md` (one line at the top of `log.md`; 1.5 MB today).
- Friction signature `session-write-request-too-large`.

## Footprint

`apps/fgos/src/routing.rs`, `apps/fgos/src/wiring/head_session/**`, `apps/fgos/src/wiring/session_write_publish.rs`,
`apps/fgos/tests/session_write_publish.rs`, `docs/platform/session-host/spec.md`, `changelog.d/board-log-line.md`.

## Steps

1. Not parked: make every `request-too-large` refusal name the limit it hit and the size sent (frame cap or input
   cap), on both the client and the host side.
2. Per the answer: (A, recommended) `session write` takes a one-line insert form (a line and `--at top|bottom`), sent
   as the line only, applied by the host to the file at the land; or (B) the board log is split by month and the
   board's instructions name the current file.
3. Owning tests in `apps/fgos/tests/session_write_publish.rs`: a line insert into a file over the frame cap lands;
   an oversized frame is refused naming the limit.

## Verify

`cargo test -p fgos --test session_write_publish` passes; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
