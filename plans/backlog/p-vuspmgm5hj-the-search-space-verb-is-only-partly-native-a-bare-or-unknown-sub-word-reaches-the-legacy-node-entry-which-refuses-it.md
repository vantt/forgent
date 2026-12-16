---
id: p-vuspmgm5hj
title: "The search-space verb is only partly native: a bare or unknown sub-word reaches the legacy Node entry, which refuses it"
status: proposed
priority: P3
area: semantic-search
workType: task
created: 2026-12-16
createdBy: secretary:fgos-gfvs@fg-server2
---

# Why

Like the doc verb, search-space is served by the Rust host for its known sub-words, but a bare or unknown sub-word falls through to bin/fgos.mjs, which refuses it. Making it fully native needs an entry in command-route-annotations.json. Found while closing plan 261210-1810-semantic-search-space.

# Done when

fgos search-space with no sub-word or an unknown one is answered by the Rust host with the same refusal on every door, with the route entry added to command-route-annotations.json and a route test that proves it.

# Notes

Source: plans/261210-1810-semantic-search-space/reports/integration.md, Named debt 6.
