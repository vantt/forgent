---
id: p-qpp3jxhqzj
title: After the next release, run fgos config refresh-docs to put back the two project doc lines of cleanup.ttlDays and watcher.actions
status: proposed
area: config
workType: task
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261222-1215-config-doc-lines-say-the-keeper-acts changed the wording in the standard and the schema and left the two matching @fgos:doc lines out of .fgos/config.yaml, because the commit hook judges the project copy against the INSTALLED standard (old wording) and the repo test against the tree standard; leaving them out passes both with two config-comment-missing-doc warnings (reports/loop-analysis.md in that plan). The lines come back with one refresh-docs once a release carries the new wording.

# Done when

A release carrying commit of that plan is active; fgos config refresh-docs restores both doc lines in .fgos/config.yaml with the new wording; the commit passes the hook; fgos config check shows no config-comment-missing-doc for those two keys.

# Notes

Not before the next release (the hook would refuse the lines while the installed wording is old). If the step is late the cost is two warnings, no red. area config.
