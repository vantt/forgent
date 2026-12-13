---
id: p-xfydaawll4
title: The gemini model table names only Hydrogen with effort suffixes, but agy now offers Gemini 4 Neon, Carbon, Hydrogen and Orchestrator; update it to what agy accepts (runner, priority high)
status: done
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

runner.modelPolicies maps every gemini tier to gemini-4-hydrogen-low, -medium, -high and -xhigh. The owner reports that agy now offers Gemini 4 Neon, Carbon, Hydrogen and a new Orchestrator model, and agy has a separate --effort flag (low, medium, high, xhigh, max), so the suffixed names may no longer be accepted. Tier-9 and tier-8 units could not run on the gemini route (q-ndntnkx57f), and it is not yet shown whether a stale model name is part of the cause.

# Done when

The exact model ids agy accepts are read from agy itself and recorded; the gemini rows of runner.modelPolicies name those ids, with effort passed by the effort flag where agy takes it; Neon, Carbon and Orchestrator are placed in the tier ladder or named as left out with a reason; fgos dispatch explain for code:implement binds a model agy runs, proven by one real unit run on the gemini route.

# Notes

Owner supplied the four names on 2026-12-04 in chat; exact ids, their order of strength and what Orchestrator is for are not yet known. The config change is the owner's to confirm. Related: q-ndntnkx57f (tier-9 wave 1 cannot run on the live route).

Owner test 2026-12-04 13:5x with account tetcu72: `agy --model gemini-4-hydrogen-high -p "say ok"` and `agy --model gemini-4-hydrogen --effort high -p "say ok"` both answered ok. So the suffixed name in the table is still accepted (or agy accepts an unknown name without complaint; not distinguished), and a stale model name is not shown to be the cause of the failed tier-9 route. What remains: place Neon, Carbon and Orchestrator in the tier ladder, and decide whether to move effort to the effort flag.

Owner test 2026-12-04 14:0x: an invalid name (`--model gemini-4-xyz`) is refused by agy with the list of available models, so `gemini-4-hydrogen-high` and `gemini-4-hydrogen` are genuinely valid and a stale model name is ruled out as the cause of the failed route. agy lists exactly: Gemini 4 Neon (Low, Medium, High, XHigh); Gemini 4 Carbon (Low, Medium, High; no XHigh); Gemini 4 Hydrogen (Low, Medium, High, XHigh); Orchestrator (Neon), Orchestrator (Carbon), Orchestrator (Argon). Left to do: place Neon, Carbon and the three Orchestrator models in the tier ladder or name them as left out, and decide whether effort moves to the effort flag.

Open: the Gemini model ladder is an owner pick (reports/phase-16-run-reliability.md fix list); both Gemini pools are quarantined on quota until 2026-12-08.

Plan 261205-1653 (2026-12-07): landed in 2fff80fdaf, same as p-fgi5l7xhzn.
