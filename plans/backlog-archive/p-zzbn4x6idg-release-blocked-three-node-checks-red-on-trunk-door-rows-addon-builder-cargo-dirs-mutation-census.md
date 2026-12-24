---
id: p-zzbn4x6idg
title: "Release blocked: three node checks red on trunk (door rows, addon builder Cargo dirs, mutation census)"
status: done
statusC: done
priority: P1
area: unplaced
workType: task
created: 2026-12-20
createdBy: supervisor:fgos-grb4@fg-server2
---

# Why

fgos release run ticket c-3023510-1797783001724 on fg-server2 at ef235e7d9d answered checks-failed from fgos coding test run --only node. Failing: every door row holds (pattern outside allowed or debt files, or a stale entry); the addon test builder respects the Cargo target and home dirs; the generated mutation census lists a Git or hook spawn outside the driver or does not match its payload. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3023510-1797783001724.log.

# Done when

The three checks are green on trunk and fgos release run answers released.

# Notes

No release is started until this row is handled (help event c5a853b1529e12ee).

Evidence of 2026-12-23: release ticket c-3218477-1797960657106 on fg-server2 answered `released` at 9b97e7c38b, so this row no longer blocks a release. The door-row and mutation-census checks passed in that run. The addon-builder check does not appear in its log, and test/distribution/native-addon.test.mjs was deferred to the full run, so that check is not yet proven green.
