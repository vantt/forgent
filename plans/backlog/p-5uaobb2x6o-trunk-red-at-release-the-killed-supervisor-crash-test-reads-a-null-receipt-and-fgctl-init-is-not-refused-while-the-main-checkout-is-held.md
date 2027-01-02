---
id: p-5uaobb2x6o
title: "Trunk red at release: the killed-supervisor crash test reads a null receipt, and fgctl init is not refused while the main checkout is held"
status: proposed
area: verification
workType: bug
created: 2026-12-31
createdBy: supervisor:fgos-tasz@fg-server
---

# Why

Release run keeper-release-1798690542511 (fg-server, 2026-12-31 04:15Z to 04:34Z, commit e11b382a30) ended checks-failed. Two of its five red tests have no backlog row, so every later release has to explain them again. Neither failed on a time limit, so a real defect is not ruled out: one says a held main checkout did not refuse fgctl init.

# Done when

The cause of each failure is named with evidence (product defect or fixture). Both tests pass repeatedly on a loaded machine and still assert the same behaviour as today.

# Notes

(1) test/run-supervisor/direct-crash-matrix.test.mjs:99, '3. a supervisor killed midway: the agent runs to its end and the next fgos run settles it from gate-exit and the outbox': TypeError, cannot read properties of null (reading 'synthesizedBy'). gate-exit.json existed and the next fgos run exited 0, but receipt.json read as null. Among the keeper release tickets on fg-server it appears only in this run.

(2) test/rust-host/fgctl-init.test.mjs:149, 'main checkout held through the kernel lock refuses init; once the holder dies it passes, and a leftover v1 .fgos/main-checkout.lock file is never read': fgctl init exited 0 while a child process was meant to hold the lock. The test took 181.5 s. Whether the holder child was still alive then is not known. It also failed in keeper-release-1798595802055 (2026-12-30).

Nobody has rerun either test alone. The log is .fgos/runtime/head-tickets/keeper/keeper-release-1798690542511.log on fg-server. The other three red tests of the run are already noted: the E3 census and the dev-host test 'concurrent dev consumers with distinct Cargo targets' in p-hmx2bqbepf, and test/rust-host/fgctl-store-conversion.test.mjs (killed at the 600 s limit, 603 s) in p-eylbr3t7hn.
