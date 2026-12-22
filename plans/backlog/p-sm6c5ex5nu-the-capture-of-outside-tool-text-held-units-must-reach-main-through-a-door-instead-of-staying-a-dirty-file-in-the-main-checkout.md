---
id: p-sm6c5ex5nu
title: The capture of outside-tool text (held units) must reach main through a door instead of staying a dirty file in the main checkout
status: proposed
area: agent-context-engine
workType: task
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

ACE holds the text other tools write into AGENTS.md or CLAUDE.md under .fgos/instructions/outside/ (spec section 9). On 2026-12-15 13:05 a capture rewrote held.json (gitnexus source AGENTS.md to CLAUDE.md, version null to 1.6.12) and gitnexus/gitnexus.md (2855 to 3528 bytes) in the main checkout and nobody committed them. They stayed dirty for a week, and the land door read them as another session's dirt (main-checkout-dirty-overlap on checkpoint and fast-lane, together with the tool's own block in AGENTS.md and CLAUDE.md). The capture is correct, the write is not landed.

# Done when

A capture of outside text no longer leaves a tracked file dirty in the main checkout: it lands once through a door (or is recorded as a fact and rendered at the checkpoint), and a test shows a changed outside block is captured and reaches origin/main with no manual step. Also answered in the same change: what `fgos coding authority render --check` and `fgos setup` report when AGENTS.md or CLAUDE.md is edited by hand outside the projection block.

# Notes

Spec: docs/platform/agent-context-engine/spec.md section 9; scan and cut: packaging-distribution spec section 9.1. Rule: writes-to-main (land once at a checkpoint, never leave an edit uncommitted in the main checkout). The two dirty files were left untouched by the delivery session; decide with the owner whether the 2026-12-15 capture is kept or discarded before the fix lands. Related: ds-xtykygnvjo-instruction-prose-change-governance (open).
