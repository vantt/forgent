---
id: p-drz2pckiuy
title: Release install refuses on doctor checks about machine state that the release did not change
status: proposed
priority: P1
area: packaging-distribution
created: 2026-12-09
createdBy: supervisor:fgos-xcfs@fg-server2
---

# Why

Release c-3693754 (2026-12-09) passed all checks and staged the tree, then apply rolled back because doctor flagged an old work item at a retired step (tsk-5db) and expired provider-capacity quarantines. These are machine-state records that no release can fix, so every release on this machine is blocked until a person clears them. The rollback also left the machine-wide ~/.local/bin/fgctl at the new release's binary while the previous release was reactivated.

# Done when

The apply step's readiness gate separates checks the release can break from pre-existing machine-state findings, so a release is not rolled back for state it did not touch. Also, a rollback restores the machine-wide fgctl it replaced, or says plainly that it kept it.

# Notes

Evidence: .fgos/runtime/head-tickets/supervisor-forgent/c-3693754-1796840006276.log (tail). Owner question q-jwwi3gcfrr. Related rows: p-7bpw76lws4, p-qejablaj6w.
