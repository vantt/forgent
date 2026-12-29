---
id: p-oilzfynt3u
title: The land spec says a failed local publish refreshes the tracking ref, but the code no longer does
status: proposed
area: land
workType: task
discoveredFrom: p-z6zpggduby
created: 2026-12-25
createdBy: lead:fgos-sa2e@fg-server2
---

# Why

Commit cf5b66e1db removed the refresh of the remote-tracking ref after a failed local publish from packages/land/rust/src/land.rs, and docs/platform/land/spec.md section 3 (Push outcomes) still says a failed publish also fetches the remote trunk into its tracking ref so that the look before the merge slot does not answer from a stale local trunk. A reader of the spec relies on behaviour that is gone.

# Done when

Section 3 of docs/platform/land/spec.md describes what the code does after a failed local publish, and says what the look before the merge slot then answers from; or the refresh is restored on purpose with its test.

# Notes

Found while merging main into plan 261224-0738-land-refuses-second-plan-branch. Already on main, not caused by that plan. Check whether a paths land can answer nothing-to-land from the stale local trunk in that window before choosing.
