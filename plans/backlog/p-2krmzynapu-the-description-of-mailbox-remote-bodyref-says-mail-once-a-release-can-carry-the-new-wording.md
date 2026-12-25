---
id: p-2krmzynapu
title: The descriptions of mailbox.remote.bodyRef and mailbox.remote.bodyLifetimeSec say mail once a release can carry the new wording
status: proposed
area: agent-mailbox
workType: task
created: 2026-12-25
createdBy: planner:fgos-53ax@fg-server2
---

# Why

Named debt of plan:261224-2206-agent-mailbox-item-is-a-mail, accepted by the owner in q-7lx4oejffr. The sentence "Whether a message to another machine leaves its body out" keeps the old word because .fgos/config.yaml:313 holds a copy of it. When the schema text changes, test/config/committed-config-render.test.mjs is red until that copy changes too, and the commit hook of the active release refuses the new copy until a release carries the wording.

# Done when

The bodyRef description says mail in core/config-schema/mailbox.schema.yaml, core/config-standard/mailbox.yaml and the @fgos:doc line of .fgos/config.yaml, and test/config/committed-config-render.test.mjs passes. The bodyLifetimeSec description says 'still takes a mail' in core/config-schema/mailbox.schema.yaml:320 and core/config-standard/mailbox.yaml:105, and `git grep -niw -e message -e messages` on those two files finds nothing.

# Notes

Needs a release between the schema change and `fgos config refresh-docs`. Way out: plans/261222-1215-config-doc-lines-say-the-keeper-acts/reports/loop-analysis.md; the earlier case is commit 7ee352a95d, then 294bbe7582 after the release was activated.

core/config-schema/mailbox.schema.yaml is a guarded path, so this is not fast-lane work. .fgos/config.yaml does not carry bodyLifetimeSec.
