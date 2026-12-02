---
id: p-f5cdjbk5lq
title: The door check does not scan plugins/, so plugin scripts are never held to a door row
status: proposed
priority: P3
area: component-authority
created: 2026-12-02
createdBy: lead:fgos-rm5j@fg-server2
---

# Why

The door check roots are bin src scripts apps packages .githooks core domains (test/architecture.test.mjs ~1788). Plan 261202-0538 named plugins/fgOS/skills/terminal/terminal-port.sh in the writer-and-session-id-environment row, but nothing enforces it: plugins/fgOS/skills/terminal/rename.sh:79 still reads FGOS_SESSION_ID directly and the door tests pass.

# Done when

plugins is a door-check root (or the plugin scripts are covered another enforced way), every door row passes with it, and rename.sh asks fgos identity instead of reading FGOS_SESSION_ID.

# Notes

Evidence: phase 7 review, 2026-12-02, plan 261202-0538-tier-0-process-and-shared-leaves-one-door. Adding the root may surface matches in other rows; each is fixed or listed as debt in the same change.
