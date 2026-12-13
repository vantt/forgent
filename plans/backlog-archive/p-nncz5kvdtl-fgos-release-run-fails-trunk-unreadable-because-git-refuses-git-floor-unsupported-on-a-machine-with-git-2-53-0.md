---
id: p-nncz5kvdtl
title: fgos release run fails trunk-unreadable because git refuses git-floor-unsupported on a machine with git 2.53.0
status: done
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

2026-12-07 16:05 (secretary, from lead:SUPERVISOR mail bb2de82e1669531c, finding of 15:5x).

Cause proven by re-probe. The file ~/.local/state/fgos/git-floor-verdict.json held one cached verdict supported=false (failed probes update-ref-no-deref and no-lazy-fetch), keyed by the release window PATH (/usr/bin:/home/vantt/.local/bin:/usr/local/bin:/usr/bin:/bin:nvm:cargo). Release ticket c-2791254 ran at 15:18:24 local, the minute the root disk was at 0 free (a gate died ENOSPC at 15:18:31), so the probes most likely failed from the full disk and driver.rs record_floor stored the negative verdict persistently, and every later release run in that environment was refused. The supervisor removed only that entry (backup in its job tmp), re-ran the same PATH, and it re-probed and recorded supported=true with every probe passed. Not yet proven end to end: fgos release run itself was not run.

Real defect to keep: a negative floor verdict caused by an I/O error (ENOSPC, a probe that cannot write) must not be cached; only a verdict from a clean probe run may persist.

Added to Done when: a test shows that a probe that fails on a write error leaves no stored unsupported record. Related disk row: p-owuhoifa2p.

2026-12-12, plan 261207-1719-speed-stability-umbrella: 6e0478ec40 and a80a431bc3: a floor probe failing on a storage I/O error stores no verdict; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
