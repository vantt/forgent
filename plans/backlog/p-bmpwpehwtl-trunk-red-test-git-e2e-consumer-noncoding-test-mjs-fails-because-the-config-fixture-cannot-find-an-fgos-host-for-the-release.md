---
id: p-bmpwpehwtl
title: "trunk red: test/git/e2e-consumer-noncoding.test.mjs fails because the config fixture cannot find an fgos host for the release"
status: proposed
area: test
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

Two tests in test/git/e2e-consumer-noncoding.test.mjs fail on main and on every branch: readEffectiveConfig in test/helpers/config-fixture.mjs reports 'no fgos host to read the config through ... release is not in the store'. Under a background run without a terminal the same test fails earlier with asker-unresolved. A land's verify cannot tell this red from a branch's own, and the h2 doc-writer-door plan landed with it as the only red check.

# Done when

Both tests in the file pass in a clean worktree and in the land verify, with the fixture reading the config through a host it can find; the test file is the one owning proof.

# Notes

Found by the h2 doc-writer-door plan, verify 9 on 2026-12-28. The test file and test/git were not touched by that plan. Compare with main before choosing the fix.
