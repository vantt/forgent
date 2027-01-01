---
id: p-eylbr3t7hn
title: test/rust-host/fgctl-stage.test.mjs hits the 600 s file limit under disk load
status: proposed
area: distribution
workType: task
discoveredFrom: p-fqka5xu435
created: 2026-12-22
createdBy: lead:fgos-bnml@fg-server
---

# Why

A supervisor report of 2026-12-22 says this file also hit the 600 s file limit, and that its note to the planner of p-fqka5xu435 could not be delivered. That row and its plan 261222-2218 cover only native-addon.test.mjs and dev-host.test.mjs, so a release can still fail on this file after the plan lands.

# Done when

The cause of the timeout is measured (wall time, CPU time and bytes written), and the file passes three times in a row inside the unchanged 600 s limit while other test files write to the same disk, with every behaviour its test titles name still proven.

# Notes

Evidence: plans/reports/supervisor-261222-2210-wake-retained-land-and-case-close.md line 25. The cause is not known yet; copying large real binaries is only a guess from the sibling files. The recorded weight in test/suite-baseline.json is 69.4 s. Do not raise the time limit.
2026-12-30, release run keeper-release-1798591052892 (fg-server): the sibling file test/rust-host/fgctl-store-conversion.test.mjs was killed at the same 600 s limit (602.5 s, SIGKILL), as it was in keeper-release-1798541189668 (noted in p-o6u7xskhvc). Whether it shares the cause is not measured.
2026-12-30, release run keeper-release-1798594406774 (fg-server, commit f8fc973a0e; the disk was full at about 08:30 while it ran): both test/rust-host/fgctl-stage.test.mjs (600.7 s) and test/rust-host/fgctl-store-conversion.test.mjs (604.5 s) were killed at the 600 s limit in the same run.
2026-12-31, release runs keeper-release-1798690542511 and keeper-release-1798691857497 (fg-server, the second on commit 51763d4e67): test/rust-host/fgctl-store-conversion.test.mjs failed in both; in the second it was killed at the 600 s limit (601.8 s, SIGKILL) while test/rust-host/fgctl-stage.test.mjs did not fail.
2027-01-01, release run keeper-release-1798766257756 (fg-server): killed at the 600 s limit (SIGKILL, 602 to 605 s) in one run: test/rust-host/fgctl-stage.test.mjs, test/rust-host/fgctl-store-conversion.test.mjs, test/rust-host/fgctl-init-activation.test.mjs and test/scripts/run-tests.test.mjs. Tests in dev-host.test.mjs (spawnSync ETIMEDOUT) and help-routes.test.mjs also failed on a child that did not finish.
2027-01-01, release run keeper-release-1798770575637 (fg-server, commit b3e9720f24, node suite 1174 s wall against 1293 s CPU, so mostly waiting): killed at the 600 s limit (600 to 604 s): test/rust-host/fgctl-stage.test.mjs, test/rust-host/fgctl-store-conversion.test.mjs, and for the first time in these notes test/rust-host/fgctl-init-preflight-tail.test.mjs and test/rust-host/release-tree.test.mjs. One test each also failed in dev-host.test.mjs (line 235, both hosts must be running) and help-routes.test.mjs (line 142, child status null). No other test failed.
2027-01-01, release run keeper-release-1798780859434 (fg-server, commit bfd27c4ae1): only two failures in the node suite. test/rust-host/fgctl-store-conversion.test.mjs was killed at the 600 s limit (604.8 s, SIGKILL) while test/rust-host/fgctl-stage.test.mjs was not listed as failing, and the dev-host test "concurrent dev consumers with distinct Cargo targets keep independent verified artifacts" failed at line 235 (both hosts must be running) after 62.0 s.
