---
id: p-cl3rqf4sdb
title: The periodic review's claude fallback seat is still refused every fgos read verb, so a review that falls back to claude settles blocked
status: proposed
priority: P1
area: supervision
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-11
createdBy: supervisor:fgos-fdvl@fg-server2
---

# Why

p-k264v7n6an was closed 2026-12-09, and the gemini seat now passes (unit-run-1796888306878-0ea140f1, 2026-12-10). When gemini or deepseek is out (provider-limit or lease-conflict), the review falls back to claude/sonnet, and there every fgos read verb (supervisor queue/plans --json, workflow records --json, events --help) answers 'This command requires approval'. Two runs on 2026-12-11 settled blocked this way, unit-run-1796978737233-5fa78b0a (claim at producer/1-fb2/runs/01/worker-output/outbox/result-1.json) and unit-run-1796978894845-6eca6679, and they raised four session-no-result events. With no finding produced, the keeper went unchecked for those hours.

# Done when

A periodic review whose seat binds to the claude executor runs the brief's fgos read verbs without an approval refusal and returns a pass or a finding claim, proven by one live review run on the claude seat.

# Notes

Follows p-k264v7n6an (done) and p-ate7pcs23w (trust seeding, done). The trust warning is gone, so what remains is the claude seat's allowed-tool list for a read-only review Unit.
