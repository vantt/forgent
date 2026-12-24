---
id: p-odfmpw6tme
title: "Release node check fails: a test leaves agy --bg-updater processes running in its temp dir"
status: proposed
priority: P1
area: testing
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-wrz6@fg-server2
---

# Why

Release ticket c-608311-1797649426101 (2026-12-19) ended checks-failed although the node suite passed 885/885: run-tests found two `agy --bg-updater --app_data_dir=antigravity-cli` processes left in its temp dir and killed them. The antigravity CLI forks a self-updater that outlives the test, so every release stays red until this is fixed.

# Done when

The node suite run by `fgos coding test run --only node` leaves no agy updater process behind (the test that starts agy disables its updater or stops and waits for it), and a release run passes its node check.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-608311-1797649426101.log (tail). Find the test that spawns agy with a temp HOME/app dir; likely an agent-CLI probe or setup test.

2026-12-24, reported by the lead of plan 261224-0717 from gate c-17247-1798086066081: seen again, the node check exited 1 with 834 passed and 0 failed because four agy --bg-updater processes were left in the suite temp dir. It was also red at the branch point.
