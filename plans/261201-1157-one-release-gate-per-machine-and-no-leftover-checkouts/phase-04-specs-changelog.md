# Phase 4: Specs and changelog

Capability: `code:implement` (doctrine). Wave 4, after phase 3.

## Inputs

- The merged behaviour of phases 1-3.
- `docs/platform/run-supervisor/spec.md`: the scope per supervisor (about line 114), the lanes section (about 190),
  the release door entries (about 394-398). `docs/platform/session-host/spec.md`: tickets and `runner-gone` (about 207).
- `changelog.d/README.md`. Documentation write door: find the unit with `fgos doc locate` and grow it; no new
  document.

## Files it may write

`docs/platform/run-supervisor/spec.md`, `docs/platform/session-host/spec.md`,
`changelog.d/261201-1157-one-release-gate-per-machine.md`.

## Steps

1. Run-supervisor spec: the gate pool beside worker lanes, the two config keys and `gate-lane-busy`; the shared
   Cargo target; the reaper at gate start and in `fgos git recover`; `--keep-checkout`. Replace the line saying
   `release check` may run beside a release with the gate-lane rule.
2. Session-host spec: a dead runner's `running` ticket is settled `runner-gone` on disk by the reaper, not only at
   read time.
3. Changelog fragment (user-visible: gates queue per machine, a new refusal code, a new flag, leftovers reaped).

## Verify

The doc checks in `npm test` pass. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
