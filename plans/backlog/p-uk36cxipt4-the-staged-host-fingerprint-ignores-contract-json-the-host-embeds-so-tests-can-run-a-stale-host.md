---
id: p-uk36cxipt4
title: The staged host fingerprint ignores contract JSON the host embeds, so tests can run a stale host
status: proposed
area: verification
workType: task
created: 2026-12-23
createdBy: agent:claude-z3j3@fg-server2
---

# Why

gitAddonSourceDigest in scripts/lib/git-addon-stage.mjs does not cover embedded contract JSON; an affected run reused a host staged before a route fix and failed.

# Done when

A change to any file the host embeds restages the host, proved by a test.

# Notes

Found while adding session finish.
