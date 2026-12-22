---
id: p-olmwetstu6
title: fgos questions ask accepts a ref anchor (#Q<n>) that does not exist in the named discussion, so the answer has no landing place
status: proposed
priority: P2
area: questions
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-dcf7@fg-server2
---

# Why

Coach report plans/reports/coach-261221-1327-question-origin-and-fast-lane-withdrawals.md, Problem 2: all three coach questions ref discussion:ds-abplbwphmm#Q1|Q2|Q3 and none of those anchors exists, so the owner's answers live only in commit messages (cc9dc9ca3e cites answer A on q-k7ooonwdzc while the store still says open). The door validates the ref's shape only.

# Done when

fgos questions ask refuses a discussion ref whose #Q<n> anchor is absent (question-unclear or a named code), with an owning test.

# Notes

Coordination-help ca3b219a7ca54ed2 (coach finding). Part (a), recording q-k7ooonwdzc before its 08:00Z default, went to the secretary by mail. Priority P2 is a placeholder the door requires; ranking is the secretary's.
