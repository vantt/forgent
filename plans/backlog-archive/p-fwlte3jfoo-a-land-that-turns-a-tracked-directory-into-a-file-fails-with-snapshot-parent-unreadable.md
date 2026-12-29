---
id: p-fwlte3jfoo
title: A land that turns a tracked directory into a file fails with snapshot-parent-unreadable
status: done
statusC: done
area: git
workType: task
discoveredFrom: p-zp66dwzjhn
created: 2026-12-26
createdBy: lead:fgos-d5io@fg-server2
---

# Why

An ordinary change (a tracked n/f replaced by a file n) cannot land, and the refusal names neither the path nor a way out. Nothing is lost.

# Done when

A land whose source replaces a tracked directory by a file, with nothing untracked in it, publishes and updates the main checkout; a test in packages/git/rust/tests/land.rs proves it, red before the fix.

# Notes

Seen on 2026-12-26 with a probe on the land fixture. Cause by reading: fingerprint in packages/git/rust/src/inspect.rs answers Missing only for NotFound; for n/f under a root where n is a file, openat gives ENOTDIR and it fails. checkout_digest in land.rs asks for that path on both sides of the move. A parent that is a symlink must stay refused.
