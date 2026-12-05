---
id: p-ah335xpqcj
title: activated_host_bin reads releasePath without the launcher's digest and absolute-root rule, so a timer could name a different release than plain fgos runs
status: done
priority: P2
area: host-runtime
created: 2026-12-04
createdBy: lead:fgos-rqxe@fg-server2
---

# Why

The launcher runs <absolute state root>/releases/<artifactDigest>/bin/fgos and refuses a bad digest or a relative state root (launcher.sh 118-132). packages/host-runtime/rust/src/activation.rs activated_host_bin reads releasePath and only checks it lies inside the release store. Tier-9 phase 2 made the managed timer name only activated_host_bin; if releasePath and artifactDigest ever disagree, the timer and plain fgos run different releases. Found by the phase-2 review (plans/261204-0915-tier-9-surface).

# Done when

activated_host_bin resolves the release by the launcher's rule (artifactDigest under an absolute state root, refusing a bad digest or relative root), or both read one shared rule; a test shows a releasePath/artifactDigest disagreement is refused, and the timer comment matches.

# Notes

Fix site host-runtime (T0), outside the tier-9 footprint.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 37ca4118d4.
