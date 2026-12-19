# Phase 04: Dead-runner tickets close; a nudge event lets the supervisor type

Rows: p-rw2ehwhro4, p-qwkcyaplwe. Capability: `code:implement`.

## Inputs

- `packages/run-supervisor/rust/src/head_ticket.rs`: ticket files `.fgos/runtime/head-tickets/<head>/<id>.json`,
  `create`, `admit`, `settle` (done or failed with a code); inline tests.
- `apps/fgos/src/wiring/head_relay.rs` (read only): the runner identity stamped on a ticket.
- `apps/fgos/src/wiring/git_incidents.rs` `live_processes` (read only): judges a ticket runner with
  `fgos_process::facts::{Record::from_json, judge_here, Verdict}`. Reuse that primitive; never copy it.
- `apps/fgos/src/wiring/supervision.rs`: `tend_on_tick` (runs `tend_heads`, `tend_disk`, `tend_question_defaults`),
  `tickets_activity` / `head_activity`, `raise_tending_failure`, `names_session`, `type_into_session`.
- `packages/supervision/rust/src/wake.rs` `impl Raise for Queue` (read only): subject is `<item>:<step>`.
- `apps/fgos/tests/supervision_verbs.rs`:
  `session_type_takes_the_cli_version_from_the_process_in_the_pane_and_is_refused_until_an_open_event_names_the_session`.
- Evidence: c-13588 kept dead pid 3578128; c-36363 showed running 4 hours (2026-12-08). Idle nudge for
  `head:secretary-miu` answered `target-not-stuck` (2026-12-15).

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/run-supervisor/rust/src/head_ticket.rs`, `packages/run-supervisor/rust/tests/head_relay.rs`,
`changelog.d/dead-runner-tickets-and-nudge-target.md`.

## Steps

1. Add a pure close in `head_ticket.rs` that settles a `running` ticket as `failed` with code `runner-gone`, going
   through the same write as `settle`; inline test.
2. Add a tending step beside `tend_heads` in `tend_on_tick`: for each `running` ticket whose runner judges
   `Verdict::Dead`, close it; `Alive`, `Unrecorded` and `Unjudged` are left. A failure is raised through
   `raise_tending_failure`. Inline test in `supervision.rs`: dead closes, the other three stay, and `head_activity`
   no longer reports Busy for a head whose only ticket was closed.
3. `names_session`: a subject also names a session when removing its last `:<step>` segment leaves one of the
   session's roles. Case in `supervision_verbs.rs`: an open idle-nudge event for head A lets `session type` reach A
   and still refuses head B.
4. Changelog fragment.

## Verify

`cargo test -p fgos-run-supervisor head_ticket`, `cargo test -p fgos --test supervision_verbs` and the inline
tests of `supervision.rs` pass; `fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit. A ticket already closed `runner-gone` stays closed; it named a dead runner.
