---
id: p-bu2olujft3
title: Capacity dispatch config has no cost-aware judgment for in-process vs out-of-process --…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Capacity dispatch config has no cost-aware judgment for in-process vs out-of-process -- `capabilities.fgos-coding-implement.prefer:"agy"` in `.fgos/config.json` applies uniformly to every item, so a genuinely tiny item pays the same out-of-process round-trip (external CLI spawn + full npm test run) to the cheaper gemini backend as a standard/heavy item, even though D-ADR0033 (docs/specs/runner.md line 2312-2396, 2026-08-16 user decision) deliberately made cli-spawn-shaped capacities always win over hasLiveTaskAccess for cost reasons. Confirmed via mechanism.mjs (decideExecutorDispatchMechanism, src/runner/dispatch/mechanism.mjs:82-96): the cli-spawn-shaped check only looks at whether the executor declares command/adapter/invocations[].via==="cli" -- it never weighs the work items own size/cost against the dispatch round-trips own fixed cost. D-ADR0033 itself is NOT in question (verified, evidence-backed: routing standard/heavy implement work to a cheaper backend on purpose is correct) -- the gap is that the decision today is a blind toggle on capacity shape alone, with no judgment step comparing cost vs value per item. Distinct from tsk-2yog (skip-load for skill/prose reading, not dispatch mechanism) and tsk-6al (fgos return re-verifying redundantly, orthogonal to which mechanism was chosen). Fix direction (not locked, corrected 2026-08-20 per user clarification): NOT a blind toggle keyed on lane label or on hasLiveTaskAccess (either shape just reintroduces the exact blind-rule pattern D-ADR0033 already rejected, moved onto a different flag) -- the dispatch decision needs a real cost-aware evaluation: compare the items actual size/value against the out-of-process round-trips fixed overhead (spawn + full verify), and only stay in-process when that overhead would exceed the tasks own cost; otherwise route to whichever backend the capacitys operator-configured preference names, exactly as D-ADR0033 intends for the case where routing is worth it. This is a live judgment made per item (a "smart soul" decision, "dung nguoi dung viec va re"), not a static config flag -- open for fgos-coding-planning/fgos-coding-exploring to decide: what signal feeds that judgment (the items own declared lane as a rough proxy, a firmer size/diff-based estimate, or something else), and where the judgment call lives (inside dispatch.mjs decide itself, or in the calling skill before it ever asks decide).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5ym
old status: todo
kind: bug
deps: none
refs: none
