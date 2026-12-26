---
id: p-qbrx6up64v
title: Taking exclusive hold of something across machines is its own component, not a part of the backlog door or the Event Store
status: proposed
area: work-item
workType: task
created: 2026-12-26
createdBy: shaper:fgos-xx3z@fg-server2
---

# Why

Owner, 2026-12-26, in ds-oeexio66vo: very many things need an exclusive hold, and it is not certain that they need the store. Inside one machine holder-lock already owns this (43 registered locks). Across machines there is no owner: the code is GitClaims in apps/fgos/src/wiring/backlog_door.rs, land, head start and presence reach into that file for it, it allows only plan and discussion claims, and it borrows the Event Store's event-seal lock, so a claim and an event sync wait for each other. A third thing that needs a claim has none: two machines discover the same backlog row at once (p-cqzv55d2w6).

# Done when

One component answers who holds a named thing across machines, from which epoch, and lets a caller take, check, hand over and release it; it does not know what the thing is. Origin stays the only arbiter. plan, discussion and the discovery start go through it, and a new kind needs a declaration, not new code. It uses no lock and no code of the Event Store or the backlog door; the old path is deleted. Its spec says when to use it and when a holder-lock is enough.

# Notes

Split from discussion ds-oeexio66vo on 2026-12-26. A new component needs the owner's answered question before fgos coding authority declare. Settled before and not reopened: origin is the only arbiter, and a hold carries an epoch and the machine's signature (settled in discussions ds-izibwo45vm and ds-czb3fvckeo; plan 261221-1051-host-aware-claims). Related: p-kmxllnn47a (one origin read for all claims), and item X1 of ds-oeexio66vo, which gives refs that are not events a lock of their own.
