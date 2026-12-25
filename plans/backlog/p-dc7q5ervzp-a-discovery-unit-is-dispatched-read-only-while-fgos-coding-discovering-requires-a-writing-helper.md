---
id: p-dc7q5ervzp
title: A discovery unit is dispatched read-only while fgos-coding-discovering requires a writing helper
status: proposed
area: workflow
workType: bug
created: 2026-12-25
createdBy: agent:shell-g7e2@fg-server2
---

# Why

domains/coding/workflows/discover.yaml:41 declares frameDefaults mutatingDispatches: 0, so every unit of the discovery workflow runs without a write grant. The skill that step discovery names (domains/coding/skills/fgos-coding-discovering/SKILL.md:73-79) requires calling the helper fgos-researching, and that helper's own contract ends by writing the round to docs/history/<feature>/RESEARCH.md (core/skills/fgos-researching/SKILL.md:99,135); the same skill forbids researching directly instead of calling the helper (line 125). A worker in that seat therefore faces a contradiction it cannot satisfy: it either breaks the helper rule or breaks the write rule. 24 friction records since 2026-12-20 across six synonymous signatures (research-helper-writes-in-read-only-run, read-only-worker-research-helper-write, research-helper-write-refused, helper-write-blocked-in-discovery, discovery-worker-cannot-write-research, read-only-research-write) all describe the same collision, and the goal it hurts is Ship Faster (core/instructions/product-priority-order.md:21) because every discovery pass spends its rounds working around it, plus Definition of Done #3 because the evidence a clear verdict cites (RESEARCH.md) is never written.

# Done when

One discovery pass completes its mandated research without meeting a write refusal: either fgos-researching returns its findings to the caller and the caller owns the write, or the discovery seat is granted exactly the write under docs/history/<feature>/ that the helper needs. One owning proof asserts that every write the discovering skill's steps require is inside the grant its seat is dispatched with (packages/workflow/rust/tests or domains/coding/rust tests), and the six signatures above record no new friction for seven days.

# Notes

The message workers repeat: a read-only dispatched run must call fgos-researching for the footprint question, and the helper's write to docs/history/<feature>/RESEARCH.md is refused. Fix the contract, not the wording alone: skill text and workflow frameDefaults must agree, and a render of the skill must carry the change (.agents/skills, .claude/skills).
