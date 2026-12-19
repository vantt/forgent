# Phase 03: A stranded head is told to restart

Row: p-2dhz7ghfux. Capability: `code:implement`.

## Inputs

- `apps/fgos/src/main.rs` (internal route dispatch: `head-relay`, `head-ticket`, `head-questions`).
- `packages/run-supervisor/rust/src/head_request.rs` (`route_request`, the child argv near line 5130).
- `packages/holder-lock/rust/src/route.rs` (the protocol text the old name falls into; read only).
- `docs/platform/run-supervisor/spec.md` section 7 (a long-lived head picks up a new release).
- `apps/fgos/src/wiring/supervision.rs` (`slots.read`, `SLOTS_OPERATION_ID`, the session list the supervisor reads).
- `packages/run-supervisor/rust/src/envelope.rs` and `head-request.v1.json` line 361 (`hostBin`, the release path a
  head was started on; its `releases/<digest>/` part is compared with `.fgos/installation/activation.json`
  `artifactDigest`).

## Footprint

`apps/fgos/src/main.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/src/envelope.rs`,
`packages/run-supervisor/rust/tests/**`,
`packages/run-supervisor/contracts/head-request-refusals.v1.json`, `packages/run-supervisor/contracts/head-request.v1.json`,
`apps/fgos/src/wiring/supervision.rs`, `docs/platform/run-supervisor/spec.md`, `changelog.d/stranded-head-restart.md`.

## Steps

1. Chosen answer (row's Done when allows either): refuse, not serve. The host answers `internal head-request` with
   one refusal code (for example `head-restart-required`) whose detail names the head's release and the active
   one, instead of falling through to the holder-lock router. Serving the old name would keep a second route alive
   (L10). Add the code to `head-request-refusals.v1.json` with a vector.
2. Have `fgos slots` mark a live head whose envelope `hostBin` names a release other than the active activation's
   `artifactDigest`, so the supervisor can list stranded heads. Add no new verb or flag.
3. Owning test: the old route name against the new host gets the refusal; the list marks a head on another release.
4. Update section 7 of the run-supervisor spec: what holds when a release renames a route (restart, not pick-up).

## Verify

`cargo test -p fgos-run-supervisor` for the new test and `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
