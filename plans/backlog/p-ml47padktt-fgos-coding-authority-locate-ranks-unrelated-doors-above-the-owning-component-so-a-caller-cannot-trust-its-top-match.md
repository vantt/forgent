---
id: p-ml47padktt
title: fgos coding authority locate ranks unrelated doors above the owning component, so a caller cannot trust its top match
status: proposed
area: component-authority
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

The verb is the one the `fgos backlog add` help and the implement skill tell a caller to use to find the owning component of a change (a new row's area, the owner check before code is written).

Observed 2026-12-22 on `fgos coding authority locate "classify backlog rows with a decision model and write the value facts"`: total 53 matches. The first two were kind `door` ids, `capability-rows-hold-jobs-and-tool-abilities` and `execution-doctor-judgments`, both matchedOn meaning, score 3, severity low. The component that really owns the change, `work-item`, came after them with score 2. Scores are small integers with ties, so the top match is arbitrary, and a caller that takes the first match picks the wrong owner. The answer also lists 53 entries with no cut-off, so a reader pays reading time for noise.

Consequence found while planning p-zsfhrpi7y4: the verb was considered as the source of a change's footprint for the discover stage and rejected as too noisy; `fgos gate risk` on a path list, by contrast, was exact on the same change.

# Done when

For a set of at least 10 sentences whose owning component is known (taken from landed commits), the owning component ranks first or second for at least 8 of them. The answer tells the caller when no match is trustworthy (a minimum score and a margin between first and second, answering unsure below them). One owning test proves the ranking and the unsure answer on that set.

# Notes

Improvement ideas, to be measured before chosen: (1) rank components above doors when the sentence names a verb, a file or a component; (2) match on the component's own spec title, paths and verbs, not only on meaning words, and return the terms that matched so the caller can judge; (3) a minimum score and a first-to-second margin, with an `unsure` answer below them; (4) cap the list (for example 5) and report the total. First step: build the 10-sentence set and record today's precision, so the change can be shown to help.
