---
id: p-j5xazjxf7x
title: fgos coding authority declare --approved-by discussion:<ds-id>#<D> resolves the discussion by one id form, so it no longer fails for both the short and the full id
status: done
statusC: done
area: coding-domain
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-2314 phase 3: the path lookup needs the short id while the status lookup needs the full id, so the verb fails either way. The agent used the answered-question form as a workaround.

# Done when

One id form is accepted for both lookups; one owning test covers declaring a component approved by a discussion decision.

# Notes

Found by plan 261220-2314 (one decision component); see its reports directory.
