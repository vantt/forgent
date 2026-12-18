# Phase 2: Coach persona carries the grant

Capability: `code:implement`. Wave 2, parallel with phase 3. Depends on phase 1 (`PROJECT_TRANSCRIPTS_RESOURCE`).
Serves criteria 3 and 4.

## Inputs

- Phase 1's commit (the resource name and the resolver behaviour).
- `packages/session-host/contracts/head-permissions.v1.json` (the `coach` row; the `mailbox`/`peers` booleans of a
  persona; `matching` text: an unmatched argv is `ask`).
- `packages/session-host/rust/src/permissions.rs` (`Cage`, `cage_of`, `head_cage`) and
  `packages/session-host/rust/tests/permissions.rs` (the owning proof of the table).
- `packages/execution/engine/src/transport_round/session_attempt.rs` (`HeadGrant`, `requirement_of`),
  `packages/execution/contracts/transport-round/session-attempt.v1.json` (its `grants` vectors) and the owning proof
  `a_heads_requirement_names_each_grant_it_has_and_the_posture_it_starts_from` in
  `packages/execution/engine/tests/transport_round.rs`.
- `apps/fgos/src/wiring/head_session/start.rs` (`place_head`: `"grant": { writes, mailbox, peers }`) and
  `apps/fgos/src/wiring/unit_run_host/session_attempt.rs` (parses `grant` into `HeadGrant`).
- `docs/platform/session-host/spec.md` (the coach persona paragraph, which today says no transcript read is granted).

## Files it may write (footprint)

`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/src/permissions.rs`,
`packages/session-host/rust/tests/permissions.rs`, `packages/execution/engine/src/transport_round/session_attempt.rs`,
`packages/execution/contracts/transport-round/session-attempt.v1.json`,
`packages/execution/engine/tests/transport_round.rs`, `apps/fgos/src/wiring/head_session/start.rs`,
`apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, `docs/platform/session-host/spec.md`.

## Steps

1. **Table.** On the `coach` persona add `"transcripts": true` (a boolean beside `mailbox` and `peers`; absent means
   false, and `head` does not set it, so no other persona inherits it). Add the row
   `{ "prefix": "config explain", "decision": "allow", "read": true }` to `coach` (its budget key
   `coach.maxTranscriptsPerRun` is read through it; without a row the argv would file an owner question). Describe
   `transcripts` in the table's `description`.
2. **Cage.** `Cage` gains `transcripts: Option<String>`: `Some(persona)` when the row says `true` (the drafts name is
   the persona, so the coach's drafts are `.fgos/observe/private/coach/`), else `None`. `head_cage` carries it.
3. **Grant.** `HeadGrant` gains `transcripts: Option<String>`; `requirement_of` pushes
   `{ "resource": PROJECT_TRANSCRIPTS_RESOURCE, "access": "read", "scope": "dispatch", "optional": false,
   "drafts": <name> }` when it is set. `place_head` writes `"transcripts"` into the request's `grant`; the unit-run
   host parses it (string or absent; anything else refused like the booleans). Update the session-attempt contract.
4. **Tests.** In `permissions.rs`: the coach's cage carries `Some("coach")`, every other persona's `None`; `config
   explain` is `allow` for the coach. Add one `grants` vector with `transcripts` to `session-attempt.v1.json` and read
   it in the owning proof in `transport_round.rs`; add one case to the inline tests of `head_session/start.rs` for the
   start request's `grant.transcripts`.
5. **Spec.** Rewrite the coach paragraph of the session-host spec: the coach's grant also binds this project's
   transcript directories read-only and its drafts directory writable (pointer to confinement spec §9.9), and it may
   run `config explain`.

## Verify

```bash
cargo test -p fgos-session-host --test permissions
cargo test -p fgos-execution-engine --test transport_round a_heads_requirement
cargo test -p fgos --bin fgos head_session
fgos coding test run --base <branch point>
```

Pass: every command exits 0.

## Rollback

`git revert` of this phase's commit: the coach starts with its old cage and no head gets the binds.
