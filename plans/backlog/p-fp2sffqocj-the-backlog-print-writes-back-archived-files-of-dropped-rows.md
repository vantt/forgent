---
id: p-fp2sffqocj
title: The backlog print writes back archived files of dropped rows with hand-written ids, so the convention test and every release fail
status: proposed
area: work-item
workType: bug
ceiling: execute
intent: plan
created: 2027-01-02
createdBy: supervisor:fgos-jdt7@fg-server2
---

# Why

The backlog print gives a file back to a closed row whose archived file was removed. When the row has a hand-written id that the convention door cannot name, the file gets the fallback name `<id>.md`. Print commit f7e648dc5f added four such files under plans/backlog-archive/: wf-coding-cutover.md, wf-nested-frame-refund.md, wf-physical-rename.md and wf-reopen-watch-measurements.md. The convention test fails on them, so every release fails its checks (keeper-release-1798899660362 on cae9c990d1).

# Done when

A backlog print writes no file and no index row for a closed row that no file holds and that the convention door cannot name. An open row keeps its file, and a closed row with a minted id still gets its file. The owning test apps/fgos/tests/backlog_print.rs covers these cases, and covers that a printed file deleted by hand stays gone after the next print. The four wf-*.md files are gone from plans/backlog-archive/ on main, the convention test passes there, and docs/platform/work-state/spec.md states the exception.

# Notes

Diagnosis, proposed fix and timing: plans/270102-2029-fast-p-fp2sffqocj/reports/lead-270102-2133-fast-lane-escalation.md. It comes from reading the source and was not yet reproduced by a test.
The fast-lane plan 270102-2029-fast-p-fp2sffqocj is withdrawn with no code written: the four files must be deleted from plans/backlog-archive/, which the fast lane does not admit (fast-lane-not-small). Full path from here.
Timing: the activated release still has the old print, which runs every 4 hours and can add the files again from about 2027-01-02 23:24 +07. The commit a release certifies must have the files deleted and no old print after that deletion.
This text was written by the supervisor on fg-server from that report, because the record held no text for the row.
