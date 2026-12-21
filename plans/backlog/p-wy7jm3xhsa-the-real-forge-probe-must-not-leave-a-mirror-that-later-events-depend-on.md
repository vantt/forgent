---
id: p-wy7jm3xhsa
title: The real-forge probe must not leave a mirror that later events depend on
status: proposed
priority: P2
area: event-store
workType: task
discoveredFrom: p-r2x5lpgkpv
mergedInto: p-kwhf2xc2mi
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The real-forge probe (2026-12-04, ref refs/fgos/events/forge-probe-mx8jitib, one forge.probe event) deleted its remote ref but this machine had already fetched the mirror, so every later event carried seen {65fdc62a...:project: 1} and 5225 events were deferred once the origin vanished, failing supervisor queue, session type and release checks. The probe cleans the remote ref but not the local mirror and cursor entries, and the release gate also touches refs/fgos (see p-kwhf2xc2mi).

# Done when

Running the probe and deleting its ref leaves no event-store dependency behind: either probe refs live in a namespace the store ignores for seen, or the probe removes its mirror and cursor entries when it deletes the remote ref; a gate test proves a release leaves refs/fgos untouched.

# Notes

Discovered 2026-12-11. Related: p-kwhf2xc2mi, p-r2x5lpgkpv.
