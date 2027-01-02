---
id: p-ruetyjdhnj
title: "Live proof: fgos git status answers in under 10 seconds on the installed release on fg-server2"
status: proposed
area: git
workType: task
discoveredFrom: p-5tprbf4be4
notBefore: 2027-01-04T11:15:00Z
waitingOn: owner:supervisor
created: 2027-01-02
createdBy: lead:fgos-gsmf@fg-server
---

# Why

Criterion 5 of plan 261224-0746-git-status-one-journal-scan can only be proven on an installed release that carries the change. The change is on main since 2027-01-02. In debug builds on fg-server the median went from 14.7 s to 4.0 s; no release with the change has been measured, and nothing was measured on fg-server2, where the 13.8 s of p-5tprbf4be4 were taken.

# Done when

On fg-server2, 24 hours after the release that carries the change is activated, time fgos git status on this repository is run twice in a row with some avg60 in /proc/pressure/io below 20, and the second run is under 10 seconds. Both times are recorded with the release digest, the chain and ledger counts and the disk pressure.

# Notes

Owner: supervisor. If the disk is busy, try again each day for 3 days, then record the time as it is and ask the owner (q-kgpxyq6qqh). If no release carries the change when this row falls due, move the instant to 24 hours after that activation. Figures so far: plans/261224-0746-git-status-one-journal-scan/reports/profile.md.
