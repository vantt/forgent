---
id: p-wo7hudzqyj
title: A test run inside a head's pane can replace that head's live session in the identity registry
status: proposed
area: identity
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-erru@fg-server
---

# Why

On 2026-12-22 at 07:18Z, while the lead of plan 261222-1138-value-facts-intake-discover ran the fgos tests from its own pane, the live registry of the project gained a session zz-omp-session (cli pi) that took the role head:lead-forgent-261222-1138-value-b59b3. The record carries the lead's real pid 269244 and pane. That id appears in the repository only in the unit tests of apps/fgos/src/wiring/mailbox_identity.rs. The lead's own handle claude-n43x no longer resolved, and a supervisor mail to the role went to mailbox forgent-pi-da. The exact test and write path are not yet proven.

# Done when

Running the fgos tests from a head's pane leaves the project's live identity registry unchanged, and a test proves it.

# Notes

Evidence: fgos identity resolve head:lead-forgent-261222-1138-value-b59b3 at 2026-12-22T07:19:50Z; mailbox message a4893cd12597f024. Likely cause to check first: tests inherit the head's environment and resolve the real project state.
