---
id: p-ec3huxnfpq
title: Rewrite the cleanup.ttlDays doc line after the one-pulse release
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

One-pulse phase 09 step 4: ttlDays is now the idle age after which a never-delivered worktree or unmerged branch is reported in the daily digest, and the head build-directory reap age; the standard still says a cleanup stage reclaims delivered items. The committed .fgos/config.yaml copies the doc line and the commit hook checks it against the installed standard, so the wording could not change before a release.

# Done when

core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml and .fgos/config.yaml (fgos config refresh-docs) carry the new wording; the config check and test/config/committed-config-render.test.mjs are green.

# Notes

Plan 261221-1511 phase 09. Avoid a colon followed by a space in the schema description (YAML).
