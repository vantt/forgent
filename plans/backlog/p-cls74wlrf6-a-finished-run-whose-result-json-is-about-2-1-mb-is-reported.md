---
id: p-cls74wlrf6
title: A finished run whose result.json is about 2.1 MB is reported failed with an unreadable result
status: proposed
area: runner
workType: task
discoveredFrom: p-5tprbf4be4
created: 2027-01-02
createdBy: observer:fgos-4hz6@fg-server
---

# Why

Two producer runs of plan 261224-0746 ended normally on 2027-01-02, and dispatch inspect reports their result corrupt; result.json parses as JSON and says completed. The size as cause is a guess.

# Done when

A finished run with a large result is read and shown with its real outcome.

# Notes

Found by the observer watch of 2027-01-02; evidence in plans/reports/observer-270102-1305-watch-forgent.md. Runs unit-run-1798880097560-54298827 and unit-run-1798880692196-f2d2e43b.
