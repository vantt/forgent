---
id: p-bxj7inppik
title: test/plugins/terminal-skill-attach.test.mjs times out at 600 s in the branch-point checkout of fgos coding verify
status: proposed
area: coding-pack
workType: bug
created: 2026-12-26
createdBy: supervisor:fgos-34ky@fg-server2
---

# Why

The lead of plan 261226-1233 reports that test/plugins/terminal-skill-attach.test.mjs ran into the 600 s limit twice, only in the checkout that fgos coding verify makes at the branch point (506b5b1448), and not in the branch's own checkout. Each time costs ten minutes of the machine's verify seat, and a baseline that times out names no failing test, so the comparison with the branch is weaker.

# Done when

The cause of the hang in the branch-point checkout is proven, and the test ends within its normal time there, or fails with a message that names what is missing.

# Notes

Raised by the lead of plan 261226-1233-drop-declared-files-from-land-and-sync (help event c645d9942c7dd535, ticket c-19781-1798276891409). The supervisor did not reproduce it or read the log; the cause is unknown. The test needs FGOS_HOST_BIN built from the same checkout and starts a terminal host harness in its before hook, which is a place to look first, not a finding.
