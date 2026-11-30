# Phase 2: Planner claim on origin

Parked: owner standing order 2026-11-30 11:20 runs this plan after 261117-0833 and 261129-0719; the reviewed branch waits only for a cargo fmt fix and its land (reports/lead-261130-1126-paused-state.md); lifts: plans/261129-0719-stop-wake-never-fire

Decisions: D6, D7, D8. Capability: `code:implement`. Wave 1, no dependencies.

## Inputs

- The discussion, §3 C6-C8, §4 D6-D8, §6 "Planner claim" and its sequence diagram.
- `apps/fgos/src/wiring/supervision.rs` `HostAdmission::admit` (line ~884): catch-up within 30 s, path clean,
  symlink refusal, stale check, `replace_durably`, publish through `session_write_publish::publisher()`, restore our
  bytes on refusal, best-effort catch-up so the loser reads the winner.
- `packages/supervision/rust/src/portfolio.rs` `admitted_text` (line ~446): edits frontmatter through the YAML
  document door, keeping every other byte.
- `apps/fgos/src/wiring/portfolio.rs` `parse_discussion` (line ~356): which frontmatter keys a discussion may carry.
- `packages/supervision/rust/src/discussion_source.rs` header: a commit that leaves the marker alone emits nothing.
- `src/session-host/head-start.mjs` `placeHead` (line ~382): resolves the planner's task with `taskOfHead`, then
  places the head; it already calls the host binary for `identity resolve` and `worktree create`.
- Owning tests: `apps/fgos/tests/supervision_verbs.rs` (two clones of one bare remote, as plan 261127-1535 criterion
  4), `packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/tests/discussion_source.rs`,
  `test/session-host/head-start.test.mjs`.

## Files it may write

`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`packages/supervision/rust/tests/discussion_source.rs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`src/session-host/head-start.mjs`, `test/session-host/head-start.test.mjs`, `apps/fgos/src/main.rs`.

## Steps

1. Move the publish half of `HostAdmission::admit` (catch-up, path clean, symlink refusal, durable write, publish,
   restore on refusal, catch-up after a lost race) into one helper in `apps/fgos/src/wiring/` that takes the path,
   the expected original and the edited bytes. `admit` calls it; nothing else of admission changes. Admission's
   tests keep passing unchanged.
2. In `packages/supervision/rust/src/portfolio.rs` add `claimed_discussion_text(text, planner, machine)`: sets
   `planner` and `host` through the YAML document door, leaves `status`, the `discussion:` marker and the body
   untouched, refuses a discussion whose status is not `settled`. And `planner_claim(discussion, planner, machine)`:
   `Claim` when no `host`; `Ours` (no commit) when `host` is this machine and `planner` is this head name (a restart
   or a rotation successor); `held-other-machine:<host>` when `host` is another machine; `held-claimed:<planner>`
   when `host` is this machine but another planner name holds it (raised, never taken over, D7).
3. Wire one internal host route (dispatched in `apps/fgos/src/main.rs` beside the other `internal` routes, not in
   the route table or help): `fgos internal claim-planner --discussion <dir> --planner <head name> --json`. It reads
   the discussion from the main checkout, decides with `planner_claim`, and on `Claim` publishes through the step-1
   helper with this machine's Identity id (never a hostname). Answers `{claimed|ours}` or one refusal code; after a
   lost race it reads the winner's `host` and answers `held-other-machine:<host>`.
4. In `src/session-host/head-start.mjs`, for persona `planner` whose task is a discussion, call that route before
   the head is placed; a refusal throws `HeadStartError` with the route's code and nothing is placed. A shaper is
   unaffected.
5. No reader change: `packages/portfolio/contracts/discussion.schema.v1.json` has `additionalProperties: true` and
   `parse_discussion` reads only the keys it needs, so `planner` and `host` pass the portfolio check as they are.
6. Tests: two clones of one bare remote claiming the same settled discussion end with one claim on origin; the loser
   restores its bytes and answers `held-other-machine:<winner>` (`supervision_verbs.rs`); `Ours` makes no commit;
   another machine's claim refuses; `claimed_discussion_text` keeps the marker and body byte for byte
   (`portfolio.rs`); a claim commit after the settling commit emits no record (`discussion_source.rs`); a refused
   claim places no planner (`head-start.test.mjs`).

## Verify

`cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-supervision --test portfolio --test
discussion_source`, `node --test test/session-host/head-start.test.mjs` pass.

## Rollback

Revert the merge commit; planner starts go back to the local guard only. Discussion files keep the extra keys,
which the old reader ignores.
