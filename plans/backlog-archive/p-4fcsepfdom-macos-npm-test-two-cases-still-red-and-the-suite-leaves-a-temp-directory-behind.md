---
id: p-4fcsepfdom
title: "macOS npm test: two cases still red and the suite leaves a temp directory behind"
status: done
statusC: done
priority: P2
area: ci
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On main at df71b04917 the macOS leg ran 1530 npm tests: 1401 passed, 2 failed. (1) test/cli/fgos-workflow-propose.test.mjs 'the proposal writes nothing...' now runs on macOS (its git-wal gap was lifted) and the case refuses a dispatch with entry-milestone-unmet: milestone decisions-locked is not reached. (2) The run ended with 'test suite left temporary directories behind: left-by-a-killed-file*: 1', so a killed-file fixture from test/scripts/run-tests.test.mjs survives on macOS. Windows npm test stays red on many cases, tracked in p-255ethjzzt and p-uaodratg6d.

# Done when

The macOS npm test leg of CI on main reports 0 failures and no leftover temp directory, or each remaining case is named in test/helpers/macos-gaps.mjs with its cause.

# Notes

Read the failing job log of a CI run on main (cross-os macos-latest, step npm test). Cause of both is not yet known; neither reproduces on Linux.
