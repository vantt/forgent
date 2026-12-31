---
id: p-32m5thketb
title: Test daemons fgosd run --home /tmp/fgosd-install-wishes-* stay alive for days after their test
status: proposed
area: runner
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-25sb@fg-server2
---

# Why

On 2026-12-29 at 09:03 fg-server2 held about 12 processes named /tmp/fgosd-install-wishes-<suffix>/bin/fgosd run --home <same directory>, started between 2026-12-26 11:26 and 2026-12-28 18:08. Two of the three looked at have the user systemd (pid 2481) as parent and one has pid 1, so nothing that started them is left to stop them. Each holds 1.4 to 3 MB and the number grows.

# Done when

After the test that makes the fgosd-install-wishes directory ends normally, fails, or is killed, no fgosd process with a home under that directory is alive; the owning test proves it.

# Notes

The test that starts them was not found: a search for the directory name in packages, apps and test gave nothing, so the name is probably built from parts. The running ones were not stopped. Related: p-mffh57yxtd (bwrap and git processes left by tests), a different process and start path.
Counted again 2026-12-31 12:12 +07 on fg-server2: 20 such processes alive, started between 2026-12-26 11:26 and 2026-12-31 02:28, each 1.4 to 3.4 MB; 16 have pid 1 as parent and 4 the user systemd. None was stopped.
