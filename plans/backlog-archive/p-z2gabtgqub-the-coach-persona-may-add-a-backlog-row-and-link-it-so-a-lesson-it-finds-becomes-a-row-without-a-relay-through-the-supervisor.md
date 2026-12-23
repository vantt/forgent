---
id: p-z2gabtgqub
title: The coach persona may add a backlog row and link it, so a lesson it finds becomes a row without a relay through the supervisor
status: done
statusC: done
area: session-host
workType: task
created: 2026-12-22
createdBy: agent:claude-7wnt@fg-server
---

# Why

The coach is the only head denied every backlog write (head-permissions.v1.json, added with the persona in f271452d2b). Every other head inherits backlog add, set, link, import and claim from the base head. When the coach finds a repeated friction signature it must raise coordination-help and wait for the supervisor or secretary to open the row, so the pair signature-to-row has no owner and the row's friction signal stays 0 (git-timeout: 16 subjects over 9 days, row p-djw435fsb4 shows friction 0). Owner decision in chat 2026-12-22: open the coach's backlog add and link, keep set, import and claim denied.

# Done when

The coach persona row in head-permissions.v1.json allows backlog add and backlog link (inherited from the base head) and still denies set, import and claim; the owning proof in packages/session-host/rust/tests/permissions.rs asserts exactly that and is renamed to say so; coach.yaml, the fgos-coach skill and the session-host spec say the coach may add and link a row and never changes one; the skill's raise-to-supervisor step for a new row is replaced by the coach adding the row itself.

# Notes

Scope is the grant and its prose only. Not in scope: carrying the signature-to-row pair into the value vector's friction field (value.rs counts friction as a waiting signal of the items it touches); that goes to the learning-loop discussion. Trust boundary: a widened grant, approved by the owner in chat on 2026-12-22 (option 1 of the coach backlog question). The near-duplicate check of backlog add bounds junk rows.
