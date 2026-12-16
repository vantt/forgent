---
id: p-wrpeybqr2e
title: "Release check runs once per machine and takes 41 minutes: share the result instead of repeating it"
status: wontfix
statusC: dropped
priority: P1
area: packaging-distribution
workType: task
created: 2026-12-15
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Every machine that needs a release check runs the whole check itself, 41 minutes each, for the same commit. The same proof is paid again on each machine.

# Done when

For one commit the release check runs in one place and other machines reuse its recorded result, proven by two machines checking the same commit with one run; a changed commit still reruns.

# Notes

From the owner's open-items review 2026-12-15 (item 4b). Related to p-vyzy7isj3z (same code compiled again on every machine).
