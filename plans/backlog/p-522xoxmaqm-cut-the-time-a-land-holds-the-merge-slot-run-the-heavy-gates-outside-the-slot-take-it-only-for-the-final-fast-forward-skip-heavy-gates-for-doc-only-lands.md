---
id: p-522xoxmaqm
title: "Cut the time a land holds the merge slot: run the heavy gates outside the slot, take it only for the final fast-forward, skip heavy gates for doc-only lands"
status: proposed
priority: P1
area: supervision
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

Owner question 2026-12-07: why does a small doc or config land get stuck behind the merge slot, and can the contact time of the landing door be cut to the minimum, for example by resyncing and testing on the own branch first and holding the slot only to land. Today the slot is held across fetch, prepare, gates, regenerate and commit (supervision spec, lead to land). A paths land of this session was refused at the backlog index step with git-timeout while the slot was held, and a backlog add was refused merge-slot-busy twice.

# Done when

The owner and a shaper settle the shape in a discussion: what runs outside the slot, what the slot still covers, how a moved tip is handled (rebase and rerun, or rerun only on footprint overlap), and which lands skip heavy gates. The discussion names how it relates to p-yiowsownsw, p-vyzy7isj3z and speed phase 17, and ends settled or paused.

# Notes

Options already floated to the owner: (1) heavy work outside the slot with a tip check and fast-forward under it; (2) doc, plan and config lands skip heavy gates through land.gates when globs; (3) batch writes to main; (4) wait for the slot instead of refusing. Trade-offs: reruns under contention, and two green changes that break together, so gates must run on the rebased tip. Owner decided this needs a discussion, not a quick pick.
