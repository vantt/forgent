# Row p-hgjdvjh2ug does not fit the fast lane

Nothing was built: no case, no worktree, no code change. The plan is withdrawn and the row needs the full path.

## Rule that stopped it

The files the row's "Done when" needs were put into a copy of `plan.md` and checked with
`fgos coding plan check <plan> --only fast-lane --input -`. No widen was sent. Answer:

- `fast-lane-not-small: 38 code paths (maxFiles is 6)`
- `fast-lane-not-small: ... matches a guarded path`, for `core/config-schema/mailbox.schema.yaml` and, under
  `packages/mailbox/contracts/`, `frame.v1.txt`, `limits.v1.json` and `remote.v1.json`

38 is a lower bound: the Rust files of the mailbox and its wiring that use an item type or id name, plus six contract,
config and spec files. In all, 70 files under `packages/mailbox` and `apps/fgos/src/wiring/mailbox*` contain the word,
not all of them for the item. The tests in `apps/fgos/tests` and the skills are in neither count.

## Stored or signed names the row does not list

The row names three to keep: the two event types and `fgos-mailbox-message/1`. The code (read, not run) has more:

| Name | Where | Why it cannot simply change |
|---|---|---|
| `fgos-mailbox-message/2` and `/3` | `apps/fgos/src/wiring/mailbox_remote.rs`, `remote.v1.json` | signing domains of payload versions 2 and 3 |
| payload value `"kind": "message"` | `KIND` in `mailbox_remote.rs`; checked in `mailbox_ingest.rs` | a receiver on an older release drops any other value as malformed |
| snapshot key `messages` | `MailboxState` in `packages/mailbox/rust/core/src/state.rs` | the struct refuses unknown fields and the key has no default, so a plain rename cannot read an existing snapshot |

A Rust field can be renamed while its stored key stays, with a serde rename and the matching name in the hand-written
serializer.

## What the full plan has to settle

1. Whether all the names above stay as stored. The shaper advises keeping the three they listed; the same reason covers
   these. The spec then lists the full set, and the row's "Done when" search has to allow it.
2. The frame text agents read: the tag `<mailbox-message>`, the `[message...]` section names and the prose of
   `frame.v1.txt`. No reader of the tag outside the mailbox was found in `packages`, `apps` or `core`; one test in
   `apps/fgos/tests/mailbox_routes.rs` asserts it.
3. The kind printed by the inbox (`report.rs` in the core) is output, separate from the wire value of the same spelling.
4. Proof that old mail is still read, verified and settled, and that two releases still exchange mail: extend the
   existing snapshot, ingest and route tests.
