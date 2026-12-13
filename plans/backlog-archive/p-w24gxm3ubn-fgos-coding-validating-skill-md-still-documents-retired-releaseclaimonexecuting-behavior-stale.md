---
id: p-w24gxm3ubn
title: fgos-coding-validating/SKILL.md still documents retired releaseClaimOnExecuting behavior (stale…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-coding-validating/SKILL.md still documents retired releaseClaimOnExecuting behavior (stale post tsk-40m D5)

fgos-coding-validating/SKILL.md (.agents/skills/fgos-coding-validating/SKILL.md:192-201, under "## Handoff") still documents the retired releaseClaimOnExecuting behavior as current fact -- "The fgos plan call also releases the item's claim back to todo the moment the item reaches executing -- this is expected and correct" -- but tsk-40m D5 (docs/history/runtime-claim-doing-separation/CONTEXT.md, 2026-08-25) retired that release: src/intake/plan.mjs:534-537 shows releaseClaimOnExecuting is now () => {}, a no-op stub, and a runtime claim stays active unbroken through clarify->executing with no release/reclaim in between. src/runner/worktree.mjs:1054-1060 already documents this correctly (states both the old pre-tsk-40m behavior and the D5 retirement); fgos-coding-validating/SKILL.md never got the equivalent update and still tells a session 'the claim may already be released, so ... must re-read the item's live status itself and re-claim before calling fgos-coding-implement directly' as if the release still happens.

Live repro from this session (tsk-myq): called fgos plan tsk-myq --verdict pass-through, then fgos list --id tsk-myq --json immediately after -- status read doing, not todo as the skill doc asserts. Confirmed via source (plan.mjs's stub) this is not a fluke.

Scope: update fgos-coding-validating/SKILL.md's Handoff section (and its Next framing in fgos-coding-implement/SKILL.md if it makes the same assumption -- check) to state the current tsk-40m D5 behavior (claim persists through executing, no release/reclaim window) instead of the retired one, citing D5. Low risk, docs-only, no code change implied.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4lh
old status: blocked
kind: docs
deps: none
refs: none
