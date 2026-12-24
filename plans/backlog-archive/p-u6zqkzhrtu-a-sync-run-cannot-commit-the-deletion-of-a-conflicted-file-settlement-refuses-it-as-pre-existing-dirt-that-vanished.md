---
id: p-u6zqkzhrtu
title: "A sync run cannot commit the deletion of a conflicted file: settlement refuses it as pre-existing dirt that vanished"
status: done
area: runner
discoveredFrom: p-3cemp2khsz
created: 2026-12-24
createdBy: lead:fgos-yo7u@fg-server
---

# Why

When the target deleted a file the branch changed, taking the deletion is the correct resolution, but the run is refused with policy-pre-existing-dirt-vanished, the merge stays open uncommitted, and a writing run of the approved frame is spent. Two plans stopped on it on 2026-12-24 (261222-1321 and 261224-0529), each needing a new owner approval for more runs.

# Done when

A run started with --sync whose worker resolves a modify/delete conflict of its own merge by deleting the file passes settlement and the runner commits the merge with the deletion; a file that was dirty before launch, is not a conflict of the run's own merge and is gone at settle is still refused by name. Both are proven by a test in the crate that owns the rule.

# Notes

Rule: classify_pre_existing_dirt in packages/execution/rust/src/run_result/attribution.rs. The run record already lists its conflicts at sync.conflicts in unit.json. Friction class: sync-modify-delete-conflict-cannot-commit. Evidence: unit-run-1798118883257-6f9b67fb.
