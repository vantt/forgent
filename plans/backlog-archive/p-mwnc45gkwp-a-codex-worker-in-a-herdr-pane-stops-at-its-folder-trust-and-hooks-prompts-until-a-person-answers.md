---
id: p-mwnc45gkwp
title: A codex worker in a herdr pane stops at its folder trust and hooks prompts until a person answers
status: wontfix
statusC: dropped
area: unplaced
workType: bug
created: 2026-12-28
createdBy: supervisor:fgos-h2t6@fg-server2
---

# Why

Replaces p-cf1280a6, which was closed done by mistake on 2026-12-28 and cannot be reopened (the vocabulary has no transition out of done). The owner chose in q-iatdxqpqcq to run one real trial and close only if it passed. The asker reports that in the trial, unit-run-1798428096307-bb0d5da8 (codex-herdr-bwrap), codex did stop at its folder trust and hooks prompts and the owner answered them by hand, so the run finishing is not a pass. The earlier TERM=dumb cause of `Continue anyway? [y/N]` was addressed by plan 261014-1710-herdr-inline-prompt-delivery; these prompts are a different stop.

# Done when

One named codex run in a herdr pane, in a worktree codex has not trusted before, goes from start to result with no person typing into the pane, and its record shows that no trust or hooks prompt waited for an answer.

# Notes

Discussion: ds-leptpmztsc-discover-p-cf1280a6, still open and held by its shaper. In q-iatdxqpqcq the chosen option says that if the trial stops, the shaper designs the fix; the question forbids changing code or the codex configuration under that answer alone.
