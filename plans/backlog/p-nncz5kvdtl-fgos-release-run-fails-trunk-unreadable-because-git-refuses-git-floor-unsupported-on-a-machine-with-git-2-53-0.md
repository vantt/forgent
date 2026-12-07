---
id: p-nncz5kvdtl
title: fgos release run fails trunk-unreadable because git refuses git-floor-unsupported on a machine with git 2.53.0
status: proposed
priority: P1
area: git
created: 2026-12-07
createdBy: supervisor:fgos-qy7o@fg-server2
---

# Why

On 2026-12-07 at 15:18, release ticket c-2791254-1796631504582 failed after 10 s with outcome trunk-unreadable, detail git Refused git-floor-unsupported (packages/git/rust/src/driver.rs require_floor). /usr/bin/git is 2.53.0. No release can run, so fixes landed on main (e91235f430 and others) never reach the activated release.

# Done when

fgos release run on this machine reads the trunk and reaches the recipe (released, nothing-new or a recipe outcome), and a test owns the floor verdict the release window gets, with an explanation of why it was unsupported here.

# Notes

Suspects to check, not proven: a stale persistent floor record under the release window's state root (recorded_floor reads it before probing), or the probe running under the release checks' new TMPDIR from e91235f430. Related done rows: p-kum6n4k3wf, p-ez232qhrbo. Supervisor help event 5cb9c80b0258c000.
