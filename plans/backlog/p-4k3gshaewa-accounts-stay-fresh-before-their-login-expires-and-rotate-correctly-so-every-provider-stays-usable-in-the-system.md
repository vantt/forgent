---
id: p-4k3gshaewa
title: Accounts stay fresh before their login expires and rotate correctly, so every provider stays usable in the system
status: proposed
priority: P1
area: execution-core
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-20
createdBy: shaper:fgos-e4me@fg-server
---

# Why

Owner 2026-12-20 (ds-paus4buons round 18, goal seat and account lifecycle stable): always keep account freshness and rotate accounts correctly so each kind of provider stays alive. Today an expired login is only detected after the fact, from the agent CLI dead-login wording on a live pane (supervision spec, Expired login is not live); no open row keeps accounts fresh ahead of expiry or checks that each provider keeps at least one usable account.

# Done when

Each configured provider keeps at least one account whose login is fresh; a login nearing expiry is refreshed or rotated before a seat binds it; a seat never binds an expired or quarantined account; proved by tests and one live week with no seat bound to an expired login.

# Notes

Goal: seat and account lifecycle stable (strategic theme GB), facet account freshness and rotation. Related rows: p-73gjgsa63q, p-kijsxfuiy5, p-zyxiffe2kh, p-ufgicxjfij, p-hajxjxbhzu.
