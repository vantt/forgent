---
id: p-oor3otdl4c
title: fgos fleet ask takes only a full machine id and answers unreachable for a name it does not know
status: proposed
area: fleet-coordination
workType: bug
source:
  - discussion:ds-t4eq5lpzgu
created: 2026-12-30
createdBy: agent:claude-nq7s@fg-server2
---

# Why

On 2026-12-30, after the first release with the query door, `fgos fleet ask fg-server distribution.running-builds` answered unreachable because the linked machine is known as fg-server-sqs7es. unreachable reads as a network fault, and mail already accepts the short name.

# Done when

The short name the other fgos verbs print is accepted, and a name that matches no linked machine is refused with a word that says so and lists the known names.

# Notes

Found by lead:FLEET while proving plan 261229-1210-fleet-coordination live.
