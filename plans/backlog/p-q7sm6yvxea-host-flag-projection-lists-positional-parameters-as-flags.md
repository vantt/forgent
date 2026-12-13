---
id: p-q7sm6yvxea
title: Host flag projection lists positional parameters as flags
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Found 2026-10-23 by the MAIL V5 review (L6a, plans/261023-0013-mailbox-v5-native-hook-door/reports/code-review-v5.md): the host's per-route flag projection lists positional parameters (e.g. mailbox send's body) as accepted --flags, so --body passes the host flag check and is refused only later by the verb (exit 4). Fixing it in the projection changes convention, friction, identity and metrics routes too and the shared test 'every native route carries the registry projection of its flags', so it belongs to host invocation routing, not to the mailbox lane.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-31k
old status: todo
kind: bug
deps: none
refs: none
