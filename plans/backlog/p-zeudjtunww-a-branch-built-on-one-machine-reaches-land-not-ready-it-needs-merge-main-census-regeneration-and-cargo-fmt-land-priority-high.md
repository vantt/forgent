---
id: p-zeudjtunww
title: "A branch built on one machine reaches land not ready: it needs merge main, census regeneration and cargo fmt (land, priority high)"
status: proposed
priority: P1
area: unplaced
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

Every branch from fg-server needed merge main, regeneration of mutation-census.v1.json (a conflict every time) and cargo fmt; land refused twice on cargo fmt --all --check.

# Done when

The lead's close step runs fmt, census, merge main and the land gates locally before it pushes, or one verb does all of it.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
