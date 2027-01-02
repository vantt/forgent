---
id: p-5tprbf4be4
title: fgos git status answers in under 10 s on this repository after compaction
status: done
statusC: done
priority: P2
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-11
createdBy: lead:fgos-sop2@fg-server2
---

# Why

Plan 261207-1719 criterion 10 set a 10 s target. After fgos git compact drained 6027 finished transfer chains, fgos git status on the active release (sha256:d281481f) went from 34 s to 13.8 s. The remaining 3.8 s comes from a part of git status that plan did not measure. The owner accepted it as named debt (q-mnivqg6lfd, option A, 2026-12-11).

# Done when

A profile of fgos git status on this repository names where the time goes, the slow part is fixed inside its existing door, and `time fgos git status` answers in under 10 s on an installed release, recorded with the release digest.

# Notes

Measurements: plans/261207-1719-speed-stability-umbrella/reports/m1-close.md. Earlier doctor measurement named Wal::scan over about 159 000 compacted ledger files as a large cost of the git group (reports/m2-doctor-time.md); a likely first suspect for git status too, unverified.
