---
id: p-ntf6atgn3r
title: A negative finding in fgos-researching and the stage skills is accepted as evidence without the
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

A negative finding in fgos-researching and the stage skills is accepted as evidence without the command that produced it, and four real errors in one session all had that shape. The skills already demand evidence: fgos-researching's own hard rules say never assert a verdict without the evidence behind it recorded in the same round and that should be fine is not a finding, and fgos-coding-validating refuses plausibility language and requires a file actually read or a command actually run. Both are written for POSITIVE claims. Neither says anything about a claim of absence, which is the shape that actually failed here: there is no test that reads this, there is no other call site, nothing else consumes this field. A negative claim from a search is only as good as the search pattern, and a wrong pattern produces a confident, evidence-shaped, false answer that reads exactly like a correct one in RESEARCH.md. Four instances in one session, all found later by running something rather than by review. One: RESEARCH.md for tsk-4kw recorded that no test anywhere reads the decisions sync-root and promote-to-component write, from grepping the matching files for decisions plural and getting no output, while the real tests use the singular e.type === decision and a variable decisionEvents, so five tests were missed. Two: that first error hid a second, because it was what made cleanup-harness.test.mjs look like the right home for the red-first test, when a test built there would have passed before the fix and proved nothing. Three: the same item described the defect as decisions folding in with kind undefined, when addDecision defaults kind to design, so the engine was actively mislabelling a branch merge as a design decision; that only surfaced when the red test printed design !== engine. Four: a probe measuring a counterfactual was written up as a claim about future behavior, filed separately as tsk-33w9. Only one of the four was caught by a gate, and that one was a positive claim, the impact-analysis posture that fgos-coding-validating correctly failed. The other three passed both skill gates untouched. Fix direction, needing shaping rather than a patch: require that a finding asserting absence carries the exact command run and its real output, so a reader can see the pattern and judge whether it was capable of matching, the same way a positive finding carries a file colon line anchor today. Candidate homes are fgos-researching's hard rules and record-every-round rule, and fgos-coding-validating's reality gate. Whether this belongs in one skill or in the shared evidence discipline all of them cite is the design question. Touches skill prose under .claude/skills, so any change must also land byte-identically in .agents, per test/skills/fgos-mirror.test.mjs. Found by reviewing this session's own errors after both items had already merged.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-xi9
old status: todo
kind: bug
deps: none
refs: none
