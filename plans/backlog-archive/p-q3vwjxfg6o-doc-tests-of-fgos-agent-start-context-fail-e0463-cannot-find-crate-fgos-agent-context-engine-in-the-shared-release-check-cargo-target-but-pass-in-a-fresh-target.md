---
id: p-q3vwjxfg6o
title: Doc-tests of fgos_agent_start_context fail E0463 (cannot find crate fgos_agent_context_engine) in the shared release-check cargo target, but pass in a fresh target
status: done
priority: P1
area: unplaced
created: 2026-12-04
createdBy: supervisor:fgos-qtza@fg-server2
---

# Why

On 2026-12-04 two tier 8 release checks at tip 29404c5dcc (tickets c-22634-1796397172317 and c-26359-1796400543184) were green on every cargo unit and integration test. Both failed only on this doc-test, which passes on the same tree in a fresh CARGO_TARGET_DIR, alone and with feature unification. The logs show cargo waiting on the build-directory lock, so a stale or contended shared target can make a release check red on a green tree.

# Done when

A release check on a tree whose doc-tests pass in a fresh target cannot fail E0463 because of the shared gate target, and one check shows it.

# Notes

Raised by the lead of 261204-0825-tier-8-delivery in supervision event e9ff971a083e0b8a. Not the same defect as p-5l2evsjdew. The hard-coded CARGO_TARGET_DIR in land.rs is an owner pick in tier 8.
Done 2026-12-05 by plan 261205-0611-stabilize-land-door-gate-and-reads, land 5f82a9421d.
