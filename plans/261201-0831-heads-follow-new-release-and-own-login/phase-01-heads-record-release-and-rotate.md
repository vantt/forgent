# Phase 1: Heads record their release; release rotation starts from the active release

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-yrnslgicc3`.

## Inputs

- `plan.md` Outcome 1 and criteria 1-2.
- Activation record: `.fgos/installation/activation.json`, format read by
  `packages/host-runtime/rust/src/activation.rs` (lines 5-36: `activationId`, `artifactDigest`, `releasePath`, ...).
- Head start: `src/session-host/head-start.mjs` (placement; `decideWake`). Rotation: `src/session-rotation/rotate.mjs`
  (`ROTATION_REASONS` line 43, `rotateHeadSession` 427, detached spawn about 657), `src/session-rotation/handoff-store.mjs`
  (`HANDOFF_REASONS` line 9), `src/util/spawn-detached-fgos.mjs` (`OWN_CLI` line 11, `spawnDetachedCli` `cliPath`
  line 20).
- How the run supervisor already follows the activation for requests: `request_host_bin` in
  `packages/run-supervisor/rust/src/head_request.rs` (145-163). Read only.

## Files it may write

`src/session-host/head-start.mjs`, `test/session-host/head-start.test.mjs`, `src/session-rotation/rotate.mjs`,
`src/session-rotation/handoff-store.mjs`, `src/util/spawn-detached-fgos.mjs`, `test/session-rotation/rotate.test.mjs`,
`test/session-rotation/handoff-store.test.mjs`.

## Steps

1. Find the record a head's start already writes (lineage or handoff record) and add `activationId`, read from the
   activation file of the project the head runs in. Do not add a new file.
2. Add reason `release` (and `login`, used by phase 3 only if phase 2's measurement requires it) to
   `ROTATION_REASONS` and `HANDOFF_REASONS`; both behave as the soft rotation.
3. For every rotation, launch the successor through the active release's entry (`releasePath` + the legacy-node
   entry the manifest names), passed as `cliPath`, never the running payload's `OWN_CLI`. If the activation cannot be
   read, refuse the rotation with a named code instead of falling back to the old payload.
4. Export one read the keeper can call (through the host) that answers, for a head, its recorded `activationId`.
5. Tests: head start records the id; a `release` rotation in a fixture with two release directories launches the
   successor from the active one; an unreadable activation refuses by name.

## Verify

`node --test test/session-host/head-start.test.mjs test/session-rotation/rotate.test.mjs
test/session-rotation/handoff-store.test.mjs` passes. Pass condition: criterion 2 and the record half of criterion 1.

## Rollback

Revert the phase's merge commit; the extra field is ignored by the old code.
