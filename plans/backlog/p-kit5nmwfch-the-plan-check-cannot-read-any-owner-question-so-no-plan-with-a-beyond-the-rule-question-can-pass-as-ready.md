---
id: p-kit5nmwfch
title: The plan check cannot read any owner question, so no plan with a Beyond the rule question can pass as ready
status: proposed
priority: P1
area: coding
workType: task
discoveredFrom: p-3b7h4nmbvs
mergedInto: p-tnzd2tweod
created: 2026-12-19
createdBy: planner:fgos-joes@fg-server
---

# Why

`fgos coding plan check <plan> --as ready` fails every Beyond-the-rule row with "questions show <id>: unknown state null". The adapter in domains/coding/rust/src/host.rs (the question-state reader) reads `data.question.state` from `fgos questions show <id> --json`, but that verb prints `{"question":{...}}` with no `data` envelope, so the state is always null. Seen 2026-12-20 on plan 261219-2355-measure-supervisor-wakes-true-false with an open question q-2uhe2ybncd. An answered question would be refused the same way.

# Done when

The plan check reads the state `fgos questions show --json` really prints; a plan whose Beyond-the-rule question is answered passes `--as ready` on that point, and an open one fails as open, not as unreadable; the owning test drives the real verb output, not a hand-built envelope.

# Notes

Found by the planner of p-3b7h4nmbvs. Either side may move (the verb gains the envelope, or the reader reads the bare shape); pick the one other readers of `questions show --json` already use.
