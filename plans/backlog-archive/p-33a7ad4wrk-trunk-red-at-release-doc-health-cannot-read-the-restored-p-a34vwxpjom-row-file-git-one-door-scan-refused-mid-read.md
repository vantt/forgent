---
id: p-33a7ad4wrk
title: "Trunk red at release: doc-health cannot read the restored p-a34vwxpjom row file; git one-door scan refused mid-read"
status: done
statusC: done
priority: P2
area: release
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-z4bu@fg-server2
---

# Why

Release ticket c-32918-1797819069879 (2026-12-21) ended checks-failed, so no release can ship until trunk is green. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-32918-1797819069879.log.

# Done when

test/scripts/doc-health.test.mjs (no backlog id repeated) and test/git/one-door.test.mjs (static scan) pass on main and fgos release run no longer answers checks-failed.

# Notes

doc-health fails with failed to read backlog item on plans/backlog/p-a34vwxpjom-windows-ci-leg-*.md, the file restored by 8cef143eef. one-door.test.mjs:58 refused repository-config-changed-during-read, possibly a concurrent config write: recheck before fixing.
