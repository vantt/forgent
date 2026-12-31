---
id: p-ankticgivo
title: A failed release run is repeated by any newer trunk commit, even a docs or backlog checkpoint one, and there is no way to hold it
status: wontfix
statusC: dropped
area: supervision
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-ds56@fg-server
---

# Why

On 2026-12-31 the keeper's release job ran on fg-server at 11:15, 11:37, 11:55, 12:13, 12:31, 12:51 and 13:23 for one set of open requests. Every run that reached the tests ended checks-failed, mostly on the same time-limit failures, and each run loaded the machine for 17 to 30 minutes. After a failure the job waits only for a commit other than the failed one, so a backlog checkpoint starts the whole suite again. The job shares the switch watcher.enabled with detect and keep, so it cannot be turned off alone.

# Done when

After a failed release, a trunk commit that changes only portfolio or documentation files starts no new run, and an operator with the right permission can hold and resume the release job alone, with the reason shown where the job's state is read.

# Notes

Seen by the secretary and the supervisor. The rule is release-on-request in docs/platform/supervision/spec.md section 1.2; the job is run_release in apps/fgos/src/wiring/supervision.rs. Last ticket: keeper-release-1798698192509. The time-limit failures themselves are rows p-eylbr3t7hn, p-hmx2bqbepf and p-nv73qllhlz.
