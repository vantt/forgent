# Phase 4: Specs and changelog

Capability: `code:implement` (doctrine). Wave 3, after phase 3.

## Inputs

- The merged behaviour of phases 1-3 and their reports.
- `docs/platform/agent-confinement/spec.md` §13.1 point 4 and §13.2, `docs/platform/session-host/spec.md` (rotation
  reasons, wake rule near line 221), `docs/platform/supervision/spec.md` (keeper).
- `changelog.d/README.md`. Documentation write door: `fgos doc locate`, grow the unit that carries the claim.

## Files it may write

`docs/platform/agent-confinement/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/supervision/spec.md`,
`changelog.d/261201-0831-heads-follow-release-and-own-login.md`.

## Steps

1. Agent-confinement spec: the host is the one refresher of a Claude login shared by confined heads and pushes the
   renewed store login into live homes of that account; home-to-store write-back stays as §13.2 says.
2. Session-host spec: the recorded `activationId`, reasons `release` (and `login` if wired), successor from the
   active release.
3. Supervision spec: the keeper's two new steps.
4. Changelog fragment (user-visible: heads follow a new release; shared Claude logins no longer log heads out).

## Verify

The doc checks in `npm test` pass. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit.
