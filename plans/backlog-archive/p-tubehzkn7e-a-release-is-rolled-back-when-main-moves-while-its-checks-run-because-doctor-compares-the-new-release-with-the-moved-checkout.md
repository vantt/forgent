---
id: p-tubehzkn7e
title: A release is rolled back when main moves while its checks run, because doctor compares the new release with the moved checkout
status: wontfix
statusC: dropped
area: distribution
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-osyg@fg-server2
---

# Why

Release c-2832410-1798182733708 pinned a0b88d736e at 15:20 on 2026-12-25 and activated at 16:20. Other plans landed in between, so doctor's active-release-matches-checkout found two changed files (land-refusals.md, two copies), fgctl upgrade exited 2 and the release was rolled back. A release takes about an hour and main takes several commits an hour, so this can hit any release run.

# Done when

A release of a pinned commit is not rolled back only because main moved on after the pin, and a payload that differs from the pinned commit still fails the release.

# Notes

Until this is fixed, main has to stay still while a release runs. For the planner: compare the payload with the released commit during a release run, or treat this one check as a warning there.
