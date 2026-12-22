# Phase 3: Presence carries a free number, per project

The signed record gains one optional field, a reader verifies what it received, and each project keeps its own
last-publish mark. First half of criterion 6, and criterion 11 (row `p-vetmecol6r`). Decision D5, answers Q3, Q4, Q6.

## Inputs

- `packages/identity/rust/src/presence.rs` (`signed_bytes`, `PresenceRecord::check`, `survey`, `Line`),
  `packages/identity/rust/src/provider.rs` (the retirement caller), `apps/fgos/src/wiring/presence.rs`.
- `DISCUSSION.md` facts F5, F6, F7 and answer Q3: same signature domain, no new one.
- `plans/backlog/p-vetmecol6r-*.md`; `docs/platform/identity/spec.md` section 5b.

## Files this phase may write

`packages/identity/rust/src/presence.rs`, `packages/identity/rust/src/provider.rs`,
`packages/identity/rust/tests/presence.rs`, `apps/fgos/src/wiring/presence.rs`, `apps/fgos/tests/backlog_door.rs`,
`docs/platform/identity/spec.md`.

## Steps

1. Add `freeLeads` (optional unsigned integer) to `PresenceRecord`, inside the signed part, omitted when absent. A
   retirement never carries it.
2. Replace `check(&self, ..)` by one constructor that takes the received JSON value: it verifies the signature over
   that value without `sig`, applies the machine and signer rules of today, then answers the parsed record. The order of today stays: the rules
   first, the signature last, because `signing::verify` pins an unknown key on first sight. Move every
   caller and delete the old function, so the next added field breaks no reader.
3. Carry the number into `Line` (for callers in process), so `standings` answers it with the verdict.
4. `OriginPresence::heartbeat` takes the number as an `Option`. `heartbeat_if_due` passes `None` for now; phase 6 fills
   it in, so `supervision.rs` is not touched here.
5. Key the observer's memory by project too: `presence-seen` is one file per observed machine, so with two origins each
   read replaces the other's value, the age restarts and a dead machine never turns stale. Keep it per presence origin
   and machine, with the same origin hash as below; `observe` takes the origin key and `survey` gets it from the
   door: `PresenceDoor` answers it, because `survey` is also called from `provider.rs`, which knows no origin. Both
   implementors (the host's `OriginPresence` and the test door) are in this phase; the host reads the URL with
   `fgos_git::Inspect::remote_url`, since `GitClaims` keeps its own private. Every age restarts once after the upgrade. Keep the last-publish mark per project: one file per presence origin (named by a hash of the clone's origin URL) under
   `<stateRoot>/identity/presence-published.d/`. Remove the single-file mark's code. The first pulse after the upgrade
   publishes once early, which is harmless.
6. Update spec section 5b (it still says presence is published from `watcher-tick` or `mailbox-sync`; the `presence` job
   does it): the per-project memory, the field, verification on received content, the per-project mark, and what an older reader
   does with a newer record (F6).

## Tests

- `tests/presence.rs`: a record with the number round-trips and verifies; a changed number fails; a signed record with a
  field this reader does not know still verifies; a record without the number reads as "missing", not 0.
- `apps/fgos/tests/backlog_door.rs`: two clones with different origins under one state root both publish within one
  interval; a second call for the same clone is still "not due".
- `tests/presence.rs`: one observer reading the same dead machine from two origins in turn judges it stale in both once
  the age passes the limit.
- `apps/fgos/src/wiring/presence.rs` is also compiled by path into `backlog_add`, `backlog_checkpoint` and
  `session_write_publish`: it may name no `crate::wiring` sibling those targets lack.

## Verify

```bash
cargo test -p fgos-identity --test presence
cargo test -p fgos --test backlog_door
cargo test -p fgos --test backlog_add --test backlog_checkpoint --test session_write_publish
fgos coding test run --base free-agent-slots-per-machine/plan
rg '"presence-published"' apps packages
```

Pass: tests green, and the last command finds nothing.

## Rollback

Revert the phase commit. The mark files of the new layout are ignored by the old code.
