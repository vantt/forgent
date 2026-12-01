# Phase 3: Mailbox list shows each head's role

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-psn35hzcfi`.

## Inputs

- `plan.md` Outcome 3 and criterion 6.
- `apps/fgos/src/wiring/mailbox_verbs.rs` `list()` (about 339-387): prints name, handle, cli, tier, liveness, and key
  with `--long`.
- `packages/mailbox/rust/core/src/report.rs` `list_text` (275-305) and the `[list.line]` template in
  `packages/mailbox/contracts/frame.v1.txt` (127-130).
- `apps/fgos/src/wiring/mailbox_identity.rs` `session_of` (74-87) returns `SessionInfo {id, handle}` only;
  Identity `Entry.roles` in `packages/identity/rust/src/directory.rs` (78-89) and `Listed.roles` (about 365) hold
  the role. Read Identity through its existing list/resolve functions; do not edit the identity crate.

## Files it may write

`apps/fgos/src/wiring/mailbox_verbs.rs`, `apps/fgos/src/wiring/mailbox_identity.rs`,
`packages/mailbox/rust/core/src/report.rs`, `packages/mailbox/rust/core/tests/report.rs`,
`packages/mailbox/contracts/frame.v1.txt`, `apps/fgos/tests/mailbox_routes.rs`.

## Steps

1. In the wiring, look up each listed entry's Identity record by handle with one directory read for the whole list
   (not one scan per line), and pass its head roles (`head:*`, `lead:*`) to the report.
2. Add an optional role field to the list line in `report.rs` and the `[list.line]` template; an entry with no role
   prints the line exactly as today. The `--json` form carries `roles` as a list.
3. Tests: the report test owns the line shape (with and without a role); `apps/fgos/tests/mailbox_routes.rs` gets one
   wiring case that a registered head's role reaches `mailbox list`.

## Verify

`cargo test -p fgos-mailbox-core --test report` and `cargo test -p fgos --test mailbox_routes` pass. Pass condition:
criterion 6 holds.

## Rollback

Revert the phase's merge commit; the list prints without roles again.
