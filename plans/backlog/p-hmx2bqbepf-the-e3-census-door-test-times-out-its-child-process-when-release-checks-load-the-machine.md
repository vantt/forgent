---
id: p-hmx2bqbepf
title: The E3 census door test times out its child process when release checks load the machine
status: proposed
area: event-store
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-vtnj@fg-server
---

# Why

test/event-store/door-fixtures.test.mjs, 'E3 census creates its own repositories and ignores caller repository paths', failed with spawnSync node ETIMEDOUT (45 s) in release run c-2756091-1797942872510 on main 6a5a433809, in the 14:00 release run c-1716149-1797921247906, and at the branch point of release check c-138597-1797938647208. Two leads measured it alone: it passes in 9 to 11 s. Trunk stays red at release and every plan has to explain the same red.

# Done when

The test passes within its limit during a release check on a loaded machine, with the same behaviour still asserted.

# Notes

Raised by the lead of plan 261222-1321-free-agent-slots-per-machine (help event b1d9a6587e4c2b7b). The same release run also saw 'a fallback runs along a chain of three candidates, one pane each' (test/run-supervisor/terminal-fallback.test.mjs) time out at 60 s waiting for the typed brief; seen once here, not confirmed as the same cause. Related: p-fqka5xu435, p-uwktdgeseo.

2026-12-29, three release runs in a row on fg-server (keeper-release-1798520877065, -1798521966695, -1798522977511): this test timed out in the full node run each time and passed in the same run's rerun of the failed files. A dev-host test (test/rust-host/dev-host.test.mjs) failed beside it each time and passed the same rerun: 'concurrent dev consumers with distinct Cargo targets keep independent verified artifacts' twice, 'dev door runs the host from INIT_CWD and cleans its artifacts with absolute Cargo output' once, there with spawnSync node ETIMEDOUT at its 30 s child limit. The release verdict still listed them as failing. In the last run the one failure that also failed the rerun was a citation without a gloss, fixed by 1805534334.
2026-12-30, release run keeper-release-1798591052892 (fg-server, commit 6d7ba7ad49): the same two tests failed again, the E3 census with ETIMEDOUT after 45 s and the dev-host test "concurrent dev consumers with distinct Cargo targets keep independent verified artifacts" with "both hosts must be running from their staged artifacts" after 64 s.
2026-12-30, release run keeper-release-1798594406774 (fg-server, commit f8fc973a0e; the disk was full at about 08:30 while it ran): the E3 census (ETIMEDOUT) and the dev-host test "concurrent dev consumers with distinct Cargo targets keep independent verified artifacts" failed again and passed the rerun of the failed files. A third one did the same: "a pane that sits idle after omp gave up on a provider wait moves the role to the next candidate without waiting for the timeout" (test/run-supervisor/terminal-fallback.test.mjs:109), 60 s waiting for the candidate 2 pane launch. Whether it shares the cause is not measured.
2026-12-31, release runs keeper-release-1798690542511 and keeper-release-1798691857497 (fg-server, the second on commit 51763d4e67): the E3 census (ETIMEDOUT after 45 s in the second run) and the dev-host test "concurrent dev consumers with distinct Cargo targets keep independent verified artifacts" ("both hosts must be running from their staged artifacts" after 64 s in the second run) failed again in both.
