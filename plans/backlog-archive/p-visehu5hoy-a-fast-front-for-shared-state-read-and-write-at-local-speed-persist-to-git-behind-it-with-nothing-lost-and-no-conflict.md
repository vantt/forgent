---
id: p-visehu5hoy
title: "A fast front for shared state: read and write at local speed, persist to git behind it, with nothing lost and no conflict"
status: done
statusC: done
area: event-store
workType: task
source:
  - discussion:ds-wp7ibx6xtx
  - discussion:ds-oeexio66vo
created: 2026-12-22
createdBy: shaper:fgos-yt2s@fg-server
---

# Why

Owner, 2026-12-22 (ds-wp7ibx6xtx round 9): git stays the truth, but using it as the main path is visibly congested by locks and lag; a view or front-proxy should be the accelerator and a safe buffer, as fast as possible, with data always persisted more slowly through git, never lost and never in conflict. Measured the same day on fg-server from head tickets since 2026-12-08: `fgos land --paths` (landing a few text files) n=95, median 100 s, p90 1582 s, max 2850 s; `fgos land` of a branch n=55, median 350 s, p90 2402 s; one origin round trip (git ls-remote) about 0.7 s, 5 runs. The tickets mix several releases, and the split between lock wait, gates and git time is not measured. Main took 119 to 465 commits a day from 12-15 to 12-21. Related lock symptom: p-r3th6yhciw (7 of 72 watcher ticks errored on contended locks).

# Done when

A settled discussion that (1) measures where the time goes for each kind of shared write (lock wait, gates, git, network); (2) states for each kind of data whether it may be written behind git or must be decided by one arbiter first; (3) defines 'not lost' (which failures it survives, and whether a second machine must hold a copy before the write is acknowledged); (4) picks the mechanism, reusing the Event Store's local log and view where they fit; and hands off to a planner.

# Notes

Starting points, not decisions: the Event Store already appends durably to a local log first and seals to git later, so a second store beside it is to be avoided (one door); its cross-machine half is the bus of ds-64l3h22msc (a transient copy, never truth). Facts that only add up can be written behind; a claim (who takes an item) cannot, because two machines would both succeed, so it needs one arbiter, today origin at about 0.7 s a round trip. Changing that arbiter touches the owner decision 'no online coordinator' (2026-10-17). Text landed on main (discussions, plans, rendered backlog) goes through the land slot and may be the largest share.
