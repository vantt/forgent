# Phase 3: The backlog add door

Decisions: D1-D5. Capability: `code:implement`. Wave 2, after phases 1 and 2 are merged.

## Inputs

- The discussion, §3 C1-C5, §4 D1-D5, §6 "Row door".
- `apps/fgos/src/wiring/portfolio.rs`: `create_item` (line ~547; its `created` default `"2026-11-21"` is the bug to
  remove), `format_backlog_item`, `check_body_sections`, `parse_backlog_item`, `parse_discussion`.
- `packages/portfolio/contracts/backlog-item.schema.v1.json` (status vocabulary: proposed, parked, in-flight, done,
  dropped).
- The verb wiring set of the nearest earlier host verb, commit `7269e49b3b` (`fgos doc locate`): `main.rs`,
  `routing.rs`, `cli_projector.rs`, `command-manifest.json`, `command-routes.json`, `command-route-annotations.json`,
  `catalog.rs`, `src/cli/command-registry.mjs`, `test/rust-host/command-routes.test.mjs`.
- `packages/session-host/contracts/head-permissions.v1.json`, persona `head` (the `questions ask` row is the model:
  a `node` policy row runs on the host, so a confined caller is served).
- `packages/run-supervisor/rust/src/head_request.rs` around line 2709: a forwarded argv runs with the envelope's step
  environment, the request body on stdin, so `--input -` works from inside a sandbox.
- Phase 1's `nearest_rows`, phase 2's publish helper.
- Owning tests: `apps/fgos/tests/portfolio_check.rs` (row writer), `packages/session-host/rust/tests/permissions.rs`
  (table), `packages/run-supervisor/rust/tests/head_request.rs` (socket wiring). The verb is new, so its behaviour
  proof gets its own file `apps/fgos/tests/backlog_add.rs`.

## Files it may write

`apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/tests/portfolio_check.rs`,
`apps/fgos/tests/backlog_add.rs`, `packages/portfolio/contracts/backlog-item.schema.v1.json`, `apps/fgos/src/main.rs`,
`apps/fgos/src/routing.rs`, `apps/fgos/src/cli_projector.rs`,
`packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`,
`packages/host-runtime/contracts/command-route-annotations.json`, `packages/host-runtime/rust/src/catalog.rs`,
`src/cli/command-registry.mjs`, `test/rust-host/command-routes.test.mjs`,
`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/tests/permissions.rs`,
`packages/run-supervisor/rust/tests/head_request.rs`.

## Steps

1. Fix `create_item`: `created` has no fixed default; the caller passes today (UTC). Add an optional `created_by`
   that `format_backlog_item` writes as `createdBy`; add `createdBy` (optional string) to the schema. Extend
   `portfolio_check.rs` for both.
2. Write the verb `fgos backlog add --input <file|->` in `apps/fgos/src/wiring/portfolio.rs`. Input JSON: `title`,
   `why`, `doneWhen`, `notes`, `area`, `priority`, optional `status`. Any `id`, `created`, `createdBy` key in the input
   is dropped. Order:
   1. caps: title 1-200 chars on one line; each section 1 byte to 8 KiB after trim; the rendered file at most 24 KiB
      (`text-over-cap`); an empty or missing section (`section-missing`); `status` other than `proposed`
      (`status-not-proposed`); priority P1-P3, or P0 only when the caller's role is a secretary head
      (`priority-owner-only`); an unknown area or priority uses the schema's own refusal;
   2. caller: role and handle from Identity for this process (the same `writer()` resolution admission uses; under a
      head socket the forwarder runs the verb with the protected envelope's environment), never from the input;
      unresolved is `caller-unresolved`;
   3. id: `fgos identity mint backlog` through the identity crate, not a shell;
   4. write: `create_item` with `status: proposed`, `created` today, `createdBy` the caller;
   5. near duplicate: phase 1's `nearest_rows` over rows not `done` or `dropped`; at or above the threshold remove the
      written file and refuse `near-duplicate` naming the row id and path ("extend it with session write, or mail its
      owner"); search unavailable keeps the row and adds the warning `dup-check-skipped` with the reason;
   6. land: phase 2's publish helper for that one path (the land door regenerates `plans/backlog.md` in the same
      commit); on refusal remove the file and answer the land's code.
   Answer `{id, path, commit, warnings}`. No input text is ever passed to a shell or spliced into an argv.
3. Wire the verb through the full verb set listed in Inputs, copying commit `7269e49b3b`'s shape; regenerate the
   manifests with the repo's own command if they are generated.
4. Add one row to persona `head` in `head-permissions.v1.json`: `{"prefix": "backlog add", "decision": "allow",
   "policy": "node"}`. Extend `permissions.rs`: every persona that inherits `head` gets `allow` for `backlog add`.
5. Tests in `apps/fgos/tests/backlog_add.rs`: one created row lands with the index in the same commit and the right
   `created` and `createdBy`; each refusal code; a `createdBy` in the input is ignored; shell metacharacters in the
   title reach the file as text; search unavailable gives `dup-check-skipped`. In `head_request.rs`: a shaper-persona
   head sends `backlog add --input -` through its socket and the verb runs on the host with the shaper's role as
   `createdBy`.

## Verify

`cargo test -p fgos --test backlog_add --test portfolio_check`, `cargo test -p fgos-session-host --test
permissions`, `cargo test -p fgos-run-supervisor --test head_request`, `node --test
test/rust-host/command-routes.test.mjs` pass.

## Rollback

Revert the merge commit; the verb and its grant row leave together. Rows created meanwhile stay valid.
