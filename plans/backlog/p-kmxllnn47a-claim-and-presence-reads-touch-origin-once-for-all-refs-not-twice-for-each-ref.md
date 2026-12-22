---
id: p-kmxllnn47a
title: Claim and presence reads touch origin once for all refs, not twice for each ref
status: proposed
area: work-item
workType: task
created: 2026-12-22
createdBy: shaper:fgos-yt2s@fg-server
---

# Why

Owner, 2026-12-22 (ds-wp7ibx6xtx round 16): calls to origin must be grouped and kept to a minimum, or coordination between machines stays slow. In the code read that day, `GitClaims::read_doc` (apps/fgos/src/wiring/backlog_door.rs) makes two origin calls for one ref (`inspect_remote`, then `fetch_refs`), and the presence door (apps/fgos/src/wiring/presence.rs, `read`) calls it once per known machine, one after another. Measured on fg-server over HTTPS to GitHub, 5 runs each: `git ls-remote` of one ref 663-756 ms; of all claim and presence refs together (69 claims, 2 presences) 715-831 ms; ping to the host 46 ms. So the cost is per call, not per ref: 70 refs cost about 0.1 s more than one. The full time of a claim was not measured.

# Done when

Reading any number of claim or presence refs in one pass makes one origin call that brings their content, shown by a test that counts calls for several refs; the time of a claim and of a presence survey is measured before and after on fg-server and written in the closing report; a claim still refuses when origin holds another holder.

# Notes

First cheap step of p-visehu5hoy, useful with or without a fast front. Also worth checking there: a create-only push needs no read first, since origin refuses it when the ref exists. The advisory review of the three layers (origin as truth, one book per project, bus) belongs to p-visehu5hoy.
