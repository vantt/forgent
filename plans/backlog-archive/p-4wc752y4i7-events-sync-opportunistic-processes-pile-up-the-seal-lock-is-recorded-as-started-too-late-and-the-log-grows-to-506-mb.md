---
id: p-4wc752y4i7
title: "events sync --opportunistic processes pile up: the seal lock is recorded as started too late, and the log grows to 506 MB"
status: wontfix
statusC: dropped
priority: P1
area: observe
workType: task
created: 2026-12-15
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Overlapping opportunistic syncs raised machine load to about 128 and slowed every command 10 to 50 times. The seal lock notes that a sync has begun only after the work starts, so a second process passes the check and starts its own. The failure repeats on any busy day.

# Done when

A second events sync --opportunistic while one runs exits at once without work, proven by a test that starts two; the log of a sync stays bounded; a load spike from overlapping syncs no longer reproduces.

# Notes

Found in the owner's open-items review 2026-12-15. Related but different: p-52fegurlvx and p-djrgdijd2c compact logs.
