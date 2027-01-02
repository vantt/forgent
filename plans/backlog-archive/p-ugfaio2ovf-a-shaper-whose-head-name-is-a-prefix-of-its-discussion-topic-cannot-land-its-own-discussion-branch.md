---
id: p-ugfaio2ovf
title: A shaper whose head name is a prefix of its discussion topic cannot land its own discussion branch
status: done
priority: P1
area: session-host
created: 2026-12-01
createdBy: supervisor:fgos-y4zk@fg-server2
---

# Why

On 2026-12-01 shaper head outside-tool-instructions settled ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context and fgos land --branch refused land-branch-not-own: discussionOfHead (src/session-host/head-plan.mjs:257) demands the head name equal the full topic or dir when a branch is given, although the same function matches by prefix without a branch. The supervisor is refused land-branch-lead-only, so the settled discussion waits on an unconfined lead and the planner cannot start.

# Done when

A shaper whose name is a unique prefix of its discussion topic lands its own discussion branch, and a shaper still cannot land another shaper's discussion branch; the owning proof in the head-plan tests covers both.

# Notes

Supervisor help event dedbbb5b401e9dfb. Workaround used: mail lead:SUPERVISOR to land the branch.

## Closing note

Landed in 917c8c02d1; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.
