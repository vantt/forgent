---
id: p-bhok66224d
title: Out-of-process worker completion-signal detector reads a [DONE] token wrapped in markdown…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Out-of-process worker completion-signal detector reads a [DONE] token wrapped in markdown backticks (`[DONE]`) as outcome:'unsignaled' (no signal) instead of a real completion -- confirmed live 2026-08-24/25 driving tsk-4e1: the out-of-process worker (agy/gemini-3.6-flash-medium) wrapped its own [DONE] token in backticks both times it reported completion, and real work had landed (verified independently via git log/git show, not the worker's own prose) both times, yet the mechanical detector reported unsignaled. This is the same class of gap tsk-5gd's fix already addressed, but in the OPPOSITE direction: tsk-5gd fixed a false-positive (a backtick-quoted [DONE] mentioned in passing being misread as a real signal); this is a false-negative (a genuine backtick-wrapped [DONE] token being misread as no-signal at all). Both are the same underlying issue -- the detector's token-matching needs to treat markdown-code-formatted [DONE] the same as a bare one, not as two different literal strings. Worth checking whether this executor/model (gemini-3.6-flash-medium via agy) has a habit of wrapping the completion token in backticks, and whether the detector's regex/match logic already handles this or needs an update.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4n2
old status: todo
kind: bug
deps: none
refs: none
