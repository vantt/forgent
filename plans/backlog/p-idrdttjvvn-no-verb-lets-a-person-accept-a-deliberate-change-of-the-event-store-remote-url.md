---
id: p-idrdttjvvn
title: No verb lets a person accept a deliberate change of the event store remote URL
status: proposed
area: platform
workType: task
discoveredFrom: p-nbczrxpzlt
created: 2026-12-23
createdBy: lead:fgos-ejmw@fg-server2
---

# Why

git-publication-refspecs refuses to approve a remote whose URL differs from the recorded approval, and says a person decides. No verb carries that decision: only restoring the old URL clears event-store-remote-changed.

# Done when

A person can accept a new URL for the event store remote through one named verb, and doctor names that verb in the event-store-remote-changed message.

# Notes

Found while reviewing plan 261223-0017-reboot-keeps-repository-identity phase 2 (apps/fgos/src/wiring/doctor/git.rs).
