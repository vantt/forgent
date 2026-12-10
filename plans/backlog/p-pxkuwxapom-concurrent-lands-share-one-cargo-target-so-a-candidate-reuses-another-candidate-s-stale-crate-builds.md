---
id: p-pxkuwxapom
title: "Concurrent lands share one cargo target, so a candidate reuses another candidate's stale crate builds"
status: done
priority: P2
area: supervision
created: 2026-12-08
---

# Why

The land gate builds in `.fgos/runtime/land/cargo-target`. Fingerprint directory names do not depend on the checkout path and cargo freshness is by mtime, so a candidate can reuse an older build of a crate that another candidate compiled, giving E0425 or E0463 failures that are not the branch's. Seen repeatedly on 2026-12-08 while two lands overlapped.

# Done when

A land candidate never reuses another candidate's artifacts: a per-candidate target, or the fingerprints of the crates the candidate changes are cleared; an owning test or a measured run shows it.

# Notes

Related: p-q3vwjxfg6o (the same E0463 symptom in the release-check target). Workaround: land serially and delete the fingerprint directories of the changed crates first. Fixed by commits 8e6e89ed88 and 6d546847f2: each land candidate compiles into its own cargo target under the land target, removed once its checkout is freed (landed with f9efaaed40).
