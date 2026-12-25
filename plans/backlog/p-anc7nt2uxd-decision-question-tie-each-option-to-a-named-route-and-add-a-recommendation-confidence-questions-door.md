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

Research evidence (2026-12-24; full text: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md, point 6; also section 7 of plans/reports/research-261224-1208-archon-refresh-vs-fgos.md):

Archon side (workflow-language.md Durable waits; .shared/ask.md; stage-check asks):
- wait: attention form message|approval|select|multi_select; options {id kebab-case unique, label, does, value}; other: true adds a free choice; recommendation {option, why, confidence low|medium|high} (select and approval only); options and recommendation may come from a previous node output; answers by ref <run-id>:<n> through CLI, API, chat or console; the engine does not care who answers; a question that changes before the first answer drops the answer and asks once more.
- Stage asks: returns.options {id, label, does, cost} and the chosen id selects the next stage (binding asks_settled has option). ask.md rules: two to four real choices, each with does and cost, one recommendation plus what would change your mind, find every decision before stopping, do not build on your own recommendation, answers come back as decisions already made.
- Not found in the current pack: if_unanswered (only in older fgOPC notes; corrected in the report).
fgOS side today (docs/platform/questions/spec.md, packages/questions/contracts/questions-input.v1.json):
- headline up to 120 chars; parts what and cause up to 600; two to four options {label up to 60, does, gain, harm, cost, recommended}; exactly one recommended; recommendation; parts.default; scope allows and forbids; blocks; deadline or boundary (grant, sandbox, protected-config, locked-law; a boundary question never defaults); questionDefaultAfterMinutes 480 applies the default (questions.defaulted) for decision questions; owner-only answers (answer-not-owner); options shown lettered, recommended first.
- Gap: no declared link from an option to the route of the asking guide it starts, so the lead picks the next step after the answer by judgment; the recommendation has no confidence.
Where fgOS is already ahead (do not copy): stated default with a measured delay, boundary class, machine-checked shape, one owner answers. Do not add multi_select.
Unverified: how the asker resumes after an answer today (supervisor successor()); whether decisions.should and mayInstead names are stable enough to be the option route values.
