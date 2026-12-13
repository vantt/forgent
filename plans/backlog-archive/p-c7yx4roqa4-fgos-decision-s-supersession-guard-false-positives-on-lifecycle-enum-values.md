---
id: p-c7yx4roqa4
title: fgos decision's supersession guard false-positives on lifecycle enum values:…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos decision's supersession guard false-positives on lifecycle enum values: SUPERSESSION_PROSE_PATTERN (src/state/store.mjs:1291) matches the bare word 'superseded' anywhere in the decision text, so a decision that merely DEFINES a vocabulary containing that token is refused with exit 4 -- 'decision text reads like a supersession but --relation supersedes:<id> was not declared' (bin/fgos.mjs:2041) -- even though it supersedes nothing. Hit live on 2026-08-25 recording D-tsk28x-15 for tsk-28x, whose text defines a document lifecycle enum 'provisional | active | superseded | retired'; the write had to be reworded to avoid the token, which means the canonical enum name could not be written into the decision log at all. Declaring --relation supersedes:<id> is not a workaround either: there is no prior decision being superseded, so the declaration would be a lie recorded in the log. Recurs for any future decision defining a vocabulary containing superseded/replaces/overrides -- exactly the shape of decisions this project writes when locking a state machine or a status enum. The guard's intent is right (tsk-1lv-1 D2/D8, from bee v2.7.0's audit of 70 prose-only supersessions) and must not be weakened: the fix is to distinguish a supersession NARRATION from a token appearing as a defined value -- e.g. skip matches inside quotes/backticks/enum-list punctuation, or require a sentence-level pattern (subject + verb toward another decision id) rather than a bare word match. Needs a unit test proving both directions: a real prose supersession without --relation is still refused, and an enum-definition text carrying the same word is accepted.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-o4f
old status: todo
kind: bug
deps: none
refs: none
