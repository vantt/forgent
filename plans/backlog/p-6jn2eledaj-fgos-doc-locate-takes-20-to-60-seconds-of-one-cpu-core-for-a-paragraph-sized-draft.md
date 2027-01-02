---
id: p-6jn2eledaj
title: fgos doc locate takes 20 to 60 seconds of one CPU core for a paragraph-sized draft
status: proposed
area: semantic-search
workType: task
source:
  - discussion:ds-lorujvg22u
created: 2026-12-27
createdBy: planner:fgos-hpxo@fg-server
---

# Why

The write procedure asks for a paragraph as the draft, but the search engine's text branch gets slow with common words. Measured 2026-12-27 on the doc-locate index of fg-server (43,043 chunks), pkm v0.9.0, one process: a 10-word sentence 0.3 to 2 s, 20 words 1.1 s, 40 words 7.3 s, 52 plain words 36 s, a plain 58-word English paragraph over 50 s; 12 distinctive words 0.15 s median. The records of fgos.doc.locate show 3 to 39 s. Every agent that writes a document pays this, so it makes agents skip the door.

# Done when

A paragraph draft of 60 to 120 words answers in under 3 s on the fgOS corpus with the model loaded, and `fgos doc locate --eval` shows no loss of recall at 3 and at 10 against the recorded gold set.

# Notes

Found by the planner of plans/261127-1003-h2-step2-core-write-door while trying the read-only index. The probable place is the BM25 query over common words in pkm (query/branches.rs); the cause is not proven. A change to the engine or to how locate builds its query changes ranking, which that plan leaves out. Evidence: reports/planner-261227-1650-door-trials.md of that plan.
