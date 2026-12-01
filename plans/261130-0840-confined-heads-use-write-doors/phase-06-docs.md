# Phase 6 — Specs and changelog

Criterion 7. Capability: `code:implement`.

## Inputs

The landed branches of phases 1-5; `docs/platform/session-host/spec.md`, `docs/platform/agent-confinement/spec.md`,
`changelog.d/README.md`. Follow the documentation write door (`fgos doc locate`) to grow the units that carry the
claim, not new documents.

## Footprint

`docs/platform/session-host/spec.md`, `docs/platform/agent-confinement/spec.md`,
`changelog.d/261130-0840-confined-heads-use-write-doors.md`.

## Steps

1. Session-host spec: the permission table decides the confined route (longest prefix, one policy per prefix); every
   head binds cli profile and mailbox name at start through the socket.
2. Agent-confinement spec: mail of a confined head goes through the socket; the writable binds remain until plan
   261124-1853 moves the bind code (named, not hidden).
3. Changelog fragment: one `- Fixed:` bullet naming widen with several paths from a confined lead, raise/wake/queue
   from a linked worktree, a shaper's branch-only discussion land, the Busy session write, and leads reachable by mail.

## Verify

`fgos doc locate "the permission table decides the confined route"` finds the session-host spec; `npm test`
(or the doc checks the land door runs) passes.

## Rollback

Revert the phase commit.
