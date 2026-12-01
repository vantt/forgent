# Phase 2: Read verbs never file an owner question

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-u6bhpvo7h5`.

## Inputs

- `plan.md` Outcome 2 and criterion 5; scan evidence `plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-ring.md`
  cause 14 (q-7hsujoydpn: a shaper's `supervisor queue` filed an owner question; q-xj5pq3sjnl and q-4dinwx2io5 are
  a lead's `supervisor queue`).
- `packages/session-host/rust/src/permissions.rs`: row field `read` (about line 53, set about 130), `matches` (247),
  `decide` (270-300; no row for the caller's persona gives `Decision::Ask` at 295-298), `route_of` (329-335).
- `packages/session-host/rust/src/forwarder.rs` about line 438 (`Planned::Ask`), and
  `packages/run-supervisor/rust/src/head_request.rs` `ask_owner` / `file_question` (1910-1994) to confirm that a
  non-`Ask` decision files nothing (read only; this phase does not edit that file).
- `packages/session-host/contracts/head-permissions.v1.json`: rows for `supervisor queue`, `supervisor plans`,
  `slots`, `session read`; the `matching` text describing `read`.

## Files it may write

`packages/session-host/rust/src/permissions.rs`, `packages/session-host/rust/src/forwarder.rs`,
`packages/session-host/rust/tests/permissions.rs`, `packages/session-host/rust/tests/forwarder.rs`,
`packages/session-host/contracts/head-permissions.v1.json`.

## Steps

1. For each of `supervisor queue`, `supervisor plans`, `slots`, `session read`, read the host handler and confirm it
   writes no state; mark the row `read: true` only then, and list each verdict (verb, handler path, writes or not)
   in `plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody/reports/phase-02-read-rows.md`.
2. In `decide`: when the caller's persona has no matching row and the longest matching row of any persona is a read
   row, return a refusal with code `read-not-granted` (the existing deny path), not `Ask`. Every other no-row case is
   unchanged. Update the table's `matching` text to say so.
3. Make sure the forwarder maps that decision to a local refusal that never reaches `ask_owner`.
4. Tests (owning file `tests/permissions.rs`, wiring proof in `tests/forwarder.rs`): a shaper and a lead asking
   `supervisor queue` get `read-not-granted`; a lead asking a non-read row it lacks still gets `Ask`; the
   supervisor still gets `allow`.

## Verify

`cargo test -p fgos-session-host --test permissions` and `cargo test -p fgos-session-host --test forwarder` pass.
Pass condition: criterion 5 holds.

## Rollback

Revert the phase's merge commit; the rows lose `read: true` and the decision returns `Ask` again.
