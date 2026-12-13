---
id: p-7bpw76lws4
title: "A release still rewrites the pin: the recipe's apply is bare fgctl upgrade, so .fgos/distribution.json can move to a new tag after fgos release run; doctor fix text still says commit the moved pin (distribution, debt)"
status: dropped
priority: P2
area: packaging-distribution
created: 2026-11-29
---

# Why

The release recipe's apply runs bare fgctl upgrade, which pins the latest tagged release, so .fgos/distribution.json can still move after fgos release run. The doctor fix text in packages/distribution/rust/src/release_rows.rs:734 still says "commit the moved pin".

# Done when

fgos release run leaves .fgos/distribution.json byte-identical (local-build upgrade path) and the doctor fix text matches.

# Notes

Named debt of plan 261129-0800-landing-load-dirty-main; source: plans/261129-0800-landing-load-dirty-main/reports/lead-261129-1545-landing-load-closing.md.

Dropped 2026-12-05 (owner order 2026-12-05 16:39, backlog cleanup): duplicate of p-qejablaj6w, whose done-when now also carries this row's requirement.
