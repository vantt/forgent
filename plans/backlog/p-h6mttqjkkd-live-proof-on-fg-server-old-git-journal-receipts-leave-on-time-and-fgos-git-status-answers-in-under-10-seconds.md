---
id: p-h6mttqjkkd
title: "Live proof on fg-server: old Git journal receipts leave on time and fgos git status answers in under 10 seconds"
status: proposed
area: git
workType: task
dependsOn:
  - p-5tprbf4be4
discoveredFrom: p-djw435fsb4
notBefore: 2027-01-07T13:12:00Z
waitingOn: owner:supervisor
created: 2026-12-24
createdBy: lead:fgos-u7to@fg-server2
---

# Why

Plan 261224-0811-git-ledger-archived-by-age is on main (5396002b31). Its criteria 6 and 7 can be shown only on the activated release.

# Done when

On fg-server, 24 hours after the release that carries the plan is activated: (6) the fgos.git.journal-pass records since activation show no more than 4 hours between two complete passes while the machine was up, and at least one pass with the trigger overdue. (7) time fgos git status answers in under 10 seconds on the second of two runs in a row; both times are recorded with the chain and ledger counts and /proc/pressure/io. Without an overdue pass, look again each day for 7 days, then record what was seen and ask the owner.

# Notes

Owner: supervisor. Due 24 hours after activation; the release is not known yet, so not-before is still to be set. An overdue pass needs plan 261224-0717-git-journal-drains-finished-transfers active; criterion 7 also needs 261224-0746-git-status-one-journal-scan. An overdue trigger alone is weak evidence: a missing stamp or a keeper that was down an hour records it on a crowded journal too. Look for an overdue pass that follows a complete one by about an hour.
