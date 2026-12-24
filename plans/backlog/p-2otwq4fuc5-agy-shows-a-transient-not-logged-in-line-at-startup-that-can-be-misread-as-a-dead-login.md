---
id: p-2otwq4fuc5
title: agy shows a transient not-logged-in line at startup that can be misread as a dead login
status: proposed
priority: P2
area: supervision
source:
  - discussion:ds-6hqx43udew
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-05
createdBy: secretary:fgos-3e7b@fg-server2
---

# Why

agy prints not logged in, runs a check, then the line disappears; owner confirmed 2026-12-05 agy-tetcu72 is logged in. The pane login classifier (LOGIN_PHRASES / classify_pane, docs/platform/supervision/spec.md) can flag a live agy head as needing login.

# Done when

a fresh agy pane during its startup check is not classified dead-login, and a truly logged-out agy still is, with one proof.

# Notes

Source: supervisor request, owner confirmation 2026-12-05.
