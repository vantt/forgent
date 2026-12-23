---
id: p-kdeef2jrvp
title: A released plan claim leaves its local ref behind, so removing the merged branch is refused branch-claimed
status: proposed
area: execution/checkout
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-6hfu@fg-server2
---

# Why

After a plan is done its claim is gone from origin and from the work-item record, but the machine keeps refs/fgos/claims/plan/<dir> and refs/fgos/remotes/origin/claims/plan/<dir>. `fgos worktree remove --branch` reads only the local refs/fgos/claims/ (fn claimed in packages/execution/checkout/src/remove.rs), so it refuses branch-claimed for a branch that is fully on main. `fgos backlog claim --release` answers claim-not-held, so no verb clears it and merged branches pile up.

# Done when

Once a plan's claim is absent from origin and the record, `fgos worktree remove --branch <merged branch> --delivered-to main` deletes the branch with no hand edit of refs. A claim still held on origin keeps refusing branch-claimed.

# Notes

Seen 2026-12-23 on fg-server2 with plan 261223-0017-reboot-keeps-repository-identity, branch p04 (tip befa7c2bdf, on main): the claim is not in git ls-remote origin, both local refs remain. Earlier wake reports of 2026-12-22 and 2026-12-23 record the same refusal code; their cause was not checked here. Which step removed the origin ref without the local one is not established. Friction class: branch-claimed-after-plan-done.
