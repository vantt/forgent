---
id: p-zz2keokpbb
title: A submit check can press Enter twice within milliseconds, so the second Enter can answer a permission dialog
status: proposed
area: session-host
workType: bug
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

In three probes of a typed wake a second Enter went out about 20 to 35 ms after the first, before the screen redrew. A permission dialog opening in that gap would be approved by the second Enter without a person.

# Done when

The submit check never sends a further Enter until the screen has had time to show the result of the first, and a test fails on the old timing.

# Notes

Seen with Claude Code under herdr in default permission mode; an approval caused this way has not been observed.
