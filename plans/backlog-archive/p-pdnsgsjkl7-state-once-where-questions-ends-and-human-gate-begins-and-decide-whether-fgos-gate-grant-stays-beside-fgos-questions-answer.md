---
id: p-pdnsgsjkl7
title: State once where questions ends and human-gate begins, and decide whether fgos gate grant stays beside fgos questions answer
status: done
statusC: done
priority: P1
area: human-gate
workType: task
parent: p-nbgjswut6j
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

fgos questions is the owner-question record (ask, answer, ack, cancel). fgos gate decides whether a step needs a human, asks through the questions door, and turns an owner answer into a frame-bound grant; gate grant answers a gate ask as the owner, or asks and answers at once when no ask is pending. questions answer on a gate ask also grants through the fold. Two answer paths for the same ask are listed as equal channels in docs/platform/human-gate/spec.md section 7, and the two component rows (questions, human-gate) say little about each other beyond questions mustNotOwn workflow gates. Owners and agents read two verbs for one act.

# Done when

Both specs and both component rows carry the same one-sentence boundary and a table of which verb an owner and an agent use for which act. Either gate grant is kept and its reason stated, or it is removed and every caller moved in the same change (L10).

# Notes

Documentation first. A removal changes a verb and its contracts: decide with the owner before code. Reads docs/platform/questions/spec.md and docs/platform/human-gate/spec.md.
