---
id: p-ecofaploih
title: Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer
status: proposed
priority: P2
area: git
workType: task
mergedInto: p-6ql7xbzfcl
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-vw7q@fg-server
---

# Why

On 2026-12-15 a 9-file paths land took 7 attempts over about two hours. Each run refused for one reason, and each refusal came after about 10 minutes of gates: cargo fmt, then the git one-door census (checked only by the pre-commit hook, after every gate was already green), then --test rejecting a .rs path (land-test-unrunnable), then land-target-ahead from another session's unpushed commit. Every one of these is a check that takes seconds. Recorded as friction class land-cheap-checks-run-after-heavy-gates.

# Done when

Before any heavy gate starts, fgos land runs the cheap checks (formatting of the changed files, the git census, --test paths it can run, target ahead of origin, plus the pre-commit checks it will meet at commit) and answers every failing one together, each with its repair command. A land whose only fault is one of these is refused in seconds, not after the gates. A test owns the behaviour.

# Notes

Related: p-rkgx7up3bt (stale cargo artifacts in the shared target turned the same land red twice) and the friction flaky-timing-test-attempt-lock-handover (a wall-clock test in the execution-engine gate failed once under load).
