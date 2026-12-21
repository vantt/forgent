---
id: p-w2y7uf2lso
title: "macOS: admit git-wal-v1 at activation so an installed release can run the writing Git verbs"
status: proposed
priority: P2
area: packaging-distribution
workType: task
dependsOn:
  - p-ciwn2xwl4i
discoveredFrom: p-l3hszu75mw
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-17
createdBy: planner:fgos-l2uf@fg-server2
---

# Why

The macOS Git WAL port makes the journal open on macOS, but every writing Git verb first needs the activation fence (require_activation_fence, packages/git/rust/src/wal.rs) and nothing places it on macOS: admit() in packages/distribution/rust/src/git_gate.rs refuses git-wal-unsupported-platform there, and gitCapabilitiesForHost in scripts/lib/release-artifact.mjs does not claim git-wal-v1 for macOS. An installed macOS release therefore answers git-fence-missing. No other row names this switch; p-ciwn2xwl4i covers only the fence primitive (tombstone placement and exchange).

# Done when

A macOS release manifest claims git-wal-v1; fgctl init on macOS runs the predecessor scan, places the fence and publishes the activation; a writing Git verb then succeeds in that project on a macOS CI runner; docs/platform/packaging-distribution/contracts/activation-binding.md and release-manifest.md no longer say macOS refuses.

# Notes

Needs the WAL port (p-l3hszu75mw) and the macOS fence placement (p-ciwn2xwl4i) first. Read whether internal quiesce-scan can read other processes argv and cwd on macOS before planning.
