---
id: p-copmhjykio
title: Stale fgos-test-run-* directories fill the /tmp quota and nothing removes them when a test run is killed
status: proposed
priority: P2
area: run-supervisor
created: 2026-12-02
createdBy: secretary:fgos-nlbq@fg-server2
---

# Why

A test run creates an fgos-test-run-* directory under /tmp and removes it only when it ends cleanly. A killed or crashed run leaves it behind, and the leftovers filled the /tmp quota on 2026-12-01 22:13 and 2026-12-02 17:10, which stalled gates and heads.

# Done when

A test run's fgos-test-run-* directory is removed when the run ends however it ends, and the next run removes any such directory left by a dead run. A killed test run leaves none behind after the next run starts.

# Notes

Owner order narrow B, 2026-12-02 17:45 (relayed by lead:SUPERVISOR). Evidence: .fgos/runtime/tmp/supervisor-help-tally.tsv. Belongs to the ops-blockers plan 261202-1740, fault 4, with p-2pv5c5o25g.
2026-12-02: plan 261202-1740, commit 85a58bc608; status stays proposed: a run in a PID namespace made without the gate (bare bwrap --unshare-pid, no FGOS_PIDNS_ANCHOR) records no anchor and its fgos-test-run-* directory is never swept, so the Done when does not hold for that case.

2026-12-03: plan 261202-1740 (85a58bc608) removes and sweeps marked test-run directories. Stays open: a run in a PID namespace made without the gate (bare bwrap --unshare-pid, no FGOS_PIDNS_ANCHOR) records no anchor, and directories made before 85a58bc608 carry no marker, so neither is swept; nothing guesses death from age.
