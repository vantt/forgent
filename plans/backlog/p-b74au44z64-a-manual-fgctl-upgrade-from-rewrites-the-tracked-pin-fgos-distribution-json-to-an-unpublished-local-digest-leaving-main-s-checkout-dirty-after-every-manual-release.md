---
id: p-b74au44z64
title: A manual fgctl upgrade --from rewrites the tracked pin .fgos/distribution.json to an unpublished local digest, leaving main's checkout dirty after every manual release
status: done
priority: P2
area: packaging-distribution
created: 2026-12-05
createdBy: supervisor:fgos-xfe4@fg-server2
---

# Why

lead:SUPERVISOR applies local releases by hand with fgctl upgrade --from; each one rewrites tracked .fgos/distribution.json to the local release digest. Landing it would pin every other machine to an unpublished build, and restoring it is undone by the next upgrade, so the main checkout keeps a dirty tracked file, which refuses any land that writes that path (rule writes-to-main). Evidence: supervisor event dbb1bb7eff5d61c7 (2026-12-05 23:08Z), answer to mail 3bc054b0ffcd36bb.

# Done when

After fgctl upgrade --from <local release> in the main checkout, git status shows .fgos/distribution.json unchanged; the local activation is recorded in an untracked file instead.

# Notes

Related: p-qejablaj6w (release run applies the checked tree and keeps the pin byte-identical) covers the fgos release run path, not the manual fgctl upgrade --from path; p-yd5xulzrqm (owner housekeeping: restore the pin) is undone by this cause. Suggested by lead:SUPERVISOR under the A2/A3 stabilization group.

2026-12-07 (supervisor): dd43f091f2 fixed only the plain `fgctl upgrade --from <path>` path. Two writers of the tracked pin remain, found on main at 01ab020e9b by planner head:planner-p-izacbgl3ou (its withdrawn plan plans/261207-1726-clear-landing-and-release-blockages keeps the facts): `fgctl repair` (packages/distribution/rust/src/init.rs:2185-2196) and an upgrade from a `file://` source (packages/distribution/rust/src/fetch.rs:227-245). Do not close this row citing dd43f091f2 alone; the Done when holds only when all three paths leave .fgos/distribution.json unchanged.

2026-12-12, plan 261207-1719-speed-stability-umbrella: fixed by dd43f091f2; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
