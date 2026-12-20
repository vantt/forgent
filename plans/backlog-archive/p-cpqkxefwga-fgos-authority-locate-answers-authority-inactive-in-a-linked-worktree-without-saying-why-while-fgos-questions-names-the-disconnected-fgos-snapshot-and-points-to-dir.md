---
id: p-cpqkxefwga
title: "fgos authority locate answers authority: inactive in a linked worktree without saying why, while fgos questions names the disconnected .fgos snapshot and points to --dir"
status: done
statusC: done
priority: P2
area: component-authority
parent: p-imqzfvepfo
created: 2026-12-09
createdBy: shaper:fgos-7lhp@fg-server
---

# Why

In discussion ds-wupmnvyeko (2026-12-09) fgos authority locate run inside a linked worktree answered {authority: inactive, total: 0} for every sentence, though the model exists in that checkout; the same command from the main checkout found matches. fgos questions in the same worktree refused clearly (the worktree .fgos is a disconnected snapshot, pass --dir <mainRoot>). A shaper or planner in a worktree reads inactive as no model and skips the locate step the skills require.

# Done when

locate (and model/check that answer inactive) run in a linked worktree either read the model of that checkout or refuse naming the reason and the --dir remedy, like questions does; one owning proof.

# Notes

Source: ds-wupmnvyeko round 1, shaper head:shaper-harness-tier. Not part of that discussion outcome.
