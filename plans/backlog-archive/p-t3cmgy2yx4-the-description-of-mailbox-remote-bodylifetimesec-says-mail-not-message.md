---
id: p-t3cmgy2yx4
title: The description of mailbox.remote.bodyLifetimeSec says mail, not message
status: wontfix
statusC: dropped
area: agent-mailbox
workType: task
mergedInto: p-2krmzynapu
created: 2026-12-25
createdBy: planner:fgos-53ax@fg-server2
---

# Why

The mail rename (plan:261224-2206-agent-mailbox-item-is-a-mail, on main as 3cc5b82dfa, closed done) left one sentence behind: criterion 6 and step 6 of phase 1 ask for it, and main still says "the longest age at which a receiver still takes a message". Found on main e3d0931990 on 2026-12-25; the owner asked the same day that the leftovers be handled.

# Done when

`git grep -niw -e message -e messages -- core/config-schema/mailbox.schema.yaml core/config-standard/mailbox.yaml` finds only the mailbox.remote.bodyRef text, one line in each file, and the change is on main.

# Notes

Two one-word edits: core/config-schema/mailbox.schema.yaml:320 and core/config-standard/mailbox.yaml:105, "still takes a message" becomes "still takes a mail". The committed .fgos/config.yaml does not carry this key, so no @fgos:doc line there changes. Small enough for the fast lane.

2026-12-25: the fast lane does not fit this row, because core/config-schema/mailbox.schema.yaml is a guarded path. Plan 261225-1131-fast-p-t3cmgy2yx4 is withdrawn and nothing was built or landed. The row goes to a planner on the full path. The kept worktree is /home/vantt/projects/forgent-worktrees/261225-1131-fast-p-t3cmgy2yx4-plan on fg-server2; on 2026-12-25 12:08 it held no change beyond main.
