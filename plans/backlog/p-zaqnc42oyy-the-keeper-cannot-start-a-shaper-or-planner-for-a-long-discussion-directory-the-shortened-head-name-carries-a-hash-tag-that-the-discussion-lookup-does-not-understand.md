---
id: p-zaqnc42oyy
title: "The keeper cannot start a shaper or planner for a long discussion directory: the shortened head name carries a hash tag that the discussion lookup does not understand"
status: proposed
area: supervision
workType: bug
created: 2026-12-23
createdBy: secretary:fgos-ptgu@fg-server
---

# Why

head_name (packages/supervision/rust/src/portfolio.rs) cuts a long directory and appends a hash tag. resolve_discussion (apps/fgos/src/wiring/head_relay.rs) looks up by plain prefix, so the tagged name matches nothing. On 2026-12-24 02:50 the start for ds-vtd7ibasfm-discover-p-32aibvgmma failed with discussion-not-found for ds-vtd7ibasfm-disc-d3e37, and round-cap followed at 02:56 with no shaper run.

# Done when

A head name the keeper derives for any discussion directory resolves back to exactly that directory, for shaper and planner, with a test on a directory longer than the name limit; a start refused before a session is placed does not use up the automatic round.

# Notes

Events 658602793574506d and be979b96490d17fb. The cause was read from the code, not reproduced. That the refused start used up the round is inferred from the order of the events. Related: p-ucnc6j52qk. Reported by the supervisor on 2026-12-24.
