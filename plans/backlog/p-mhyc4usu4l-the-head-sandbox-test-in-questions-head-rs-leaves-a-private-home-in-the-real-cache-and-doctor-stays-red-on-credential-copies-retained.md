---
id: p-mhyc4usu4l
title: the head sandbox test in questions_head.rs leaves a private home in the real ~/.cache and doctor stays red on credential-copies-retained
status: proposed
area: run-supervisor
workType: bug
created: 2026-12-30
createdBy: agent:claude-nq7s@fg-server2
---

# Why

On fg-server2, 2026-12-30: each run of apps/fgos/tests/questions_head.rs writes ~/.cache/fgos-confinement/head-sandbox-proof under the real account home. Its run directory is in a temp dir that is removed, so no step finalizes it and doctor fails credential-copies-retained, warning that it may hold the only valid login. Seen to hold only the owner marker. It was deleted and came back with the next test run.

# Done when

The test keeps every private home under its own temporary directory, and doctor passes this check after a full test run.

# Notes

Found by lead:FLEET while cleaning leftovers on the owner request.
