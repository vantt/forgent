# Phase 09: One board-log line from a confined head

Owner answered A (the one-line insert form) in chat on 2026-12-20 (q-sykfwliuxq; store answer pending).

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

1. Make every `request-too-large` refusal name the limit it hit and the size sent (frame cap or input
   cap), on both the client and the host side.
2. Answer A: `session write` takes a one-line insert form (a line and `--at top|bottom`), sent
   as the line only, applied by the host to the file at the land.
3. Owning tests in `apps/fgos/tests/session_write_publish.rs`: a line insert into a file over the frame cap lands;
   an oversized frame is refused naming the limit.

## Verify

`cargo test -p fgos --test session_write_publish`, `cargo test -p fgos-run-supervisor --test all head_write` and `cargo test -p fgos --bin fgos confined_tests` pass; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.

## Done notes

On main the client frame cap and the host's oversize `bad-frame` already named limit and size; this phase unified the frame-cap code to `request-too-large` (was `text-over-cap` in `routing.rs`), made the stdin refusal name bytes read and the frame cap, and added the insert form (`--line`, `--at`). Owning proofs: `head_write_line_adds_one_line_at_the_top_or_bottom_of_a_file_over_the_frame_cap_sent_as_the_line_only` (host rules), `a_line_insert_into_a_file_over_the_frame_cap_lands` (wiring), `confined_tests` (client). The supervisor's grant (`plans`, `plans/backlog/*`) does not name the board log path for `session write` (`names_grant` is exact or one level under `<dir>/*`); widening it was a grant question for the owner, who answered A in chat on 2026-12-21: the grant is now given, exactly that path and only to the supervisor (`packages/session-host/contracts/head-permissions.v1.json`).
