---
id: p-3zmm5jihmg
title: fgos supervisor plans answers reply-too-large from the supervisor head, so a wake cannot read the plan view
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-4e54@fg-server
---

# Why

On 2026-12-22 at 23:34 on fg-server, `fgos supervisor plans --json` run by head:supervisor-forgent was refused `reply-too-large`: the host verb answered 60139 bytes and one reply carries 60000. Without `--json` the answer is the same, and the verb has no filter or paging flag. The supervisor skill reads this view on every wake for admissible, leadLive, leadsWaiting and overlaps. The view grows with the number of plans, so later wakes are expected to fail too.

# Done when

`fgos supervisor plans --json` run from the supervisor head answers every ready and running plan with its admission and lead fields within the reply limit on this repository's store, and the size no longer grows with the number of finished plans. A test at the owner of the view covers a store with many finished plans.

# Notes

Workaround used: `fgos backlog show` per plan and phase, `fgos session list` and `fgos supervisor records`; these do not give admissible, leadsWaiting or overlaps. What fills the 60139 bytes was not measured. Related: p-plowcjzpob (another view a head cannot read, with a different code).
