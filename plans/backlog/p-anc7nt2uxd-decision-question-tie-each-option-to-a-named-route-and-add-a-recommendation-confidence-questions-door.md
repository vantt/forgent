---
id: p-anc7nt2uxd
title: "Decision question: tie each option to a named route and add a recommendation confidence (questions door)"
status: proposed
area: questions
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

A question already carries per-option gain/harm/cost, one recommended option, a stated default, a deadline and boundary, but nothing says which route of the guide each option starts, so the lead decides the next step by judgment after the answer, and the recommendation has no confidence. Archon asks carry options with id, does and cost where the chosen id selects the next stage, and the recommendation has confidence low|medium|high. Evidence: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md point 6. Archon has no stated default in its current pack, so fgOS stays ahead there.

# Done when

1) packages/questions/contracts/questions-input.v1.json accepts an optional per-option route that names a decision route of the asking guide (decisions.should or mayInstead) and an optional recommendation confidence low|medium|high; both optional and schema-version-1 compatible. 2) fgos questions show prints them; the answer records the option route so the asker resumes at a listed route. 3) A question without them is still valid. 4) One owning proof in packages/questions; spec docs/platform/questions/spec.md and core/skills/_shared/owner-communication.md updated.

# Notes

Owner choice of 2026-12-24: group (c) of three. Do not add multi_select. Keep one door (questions); do not add a second answer path. Unverified: how the asker resumes after an answer today (supervisor successor()).
