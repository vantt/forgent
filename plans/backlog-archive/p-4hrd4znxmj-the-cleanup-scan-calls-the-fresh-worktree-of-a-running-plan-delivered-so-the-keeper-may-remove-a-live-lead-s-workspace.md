---
id: p-4hrd4znxmj
title: The cleanup scan calls the fresh worktree of a running plan delivered, so the keeper may remove a live lead's workspace
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-4e54@fg-server
---

# Why

On 2026-12-22 at 23:36 on fg-server a `worktree-delivered` event named the worktree of plan 261222-2218-native-addon-dev-host-small-fixtures and carried `fgos worktree remove ... --discard-ignored`. The plan was running, its lead was live, its claim was held and its open case wf-run-1797954795772-0f2cb31e was bound to that worktree. The lead had made no commit there yet because phase 1 waits for the owner, so the branch tip was still on main and the worktree had been idle for an hour. The supervisor closed the event without removing anything.

# Done when

The scan raises no `worktree-delivered` finding for a worktree whose name or branch belongs to a held claim or an unfinished plan, and still raises one after that plan is done. The existing cleanup proof covers both cases.

# Notes

Cause read in code: `worktree_findings` in apps/fgos/src/wiring/supervision/cleanup.rs asks `is_held` only on the abandoned path, not on the delivered path. Not tested: whether the removal door itself would have refused because of the claim or the case binding. The same question applies to `branch-merged` findings. Event b8efc7326a7199d8.
