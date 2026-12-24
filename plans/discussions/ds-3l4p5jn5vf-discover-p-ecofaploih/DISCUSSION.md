---
id: ds-3l4p5jn5vf
title: "Discovery: Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer"
status: open
source:
  - p-ecofaploih
created: 2026-12-24
case: wf-run-1798073234932-290b9021
---

# Discovery: Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise no longer holds. fgos land runs no gate, format or test command, --test is retired, and a paths land syncs (target ahead) before it commits. Verification now happens before land, in the domain doctrine and `fgos coding verify`, which stops at the first red check.

**Open: the missing point**

> Which outcome the item should have now: (A, recommended) retarget it to the pre-land step, so `fgos coding verify` runs every seconds-long check (formatting, and the git census if wanted) before the affected tests and reports all failures together with repair commands, leaving land unchanged; (B) close it as covered by the split that made land a trunk transaction only, leaving format enforcement on unverified lands to other rows; or (C) put cheap checks back inside fgos land, which reverses the settled decision that land runs no command. Scope: this item only.

**Evidence**

> docs/platform/land/spec.md:36 - fgos land runs no shell command
> docs/platform/land/spec.md:41 - verification (tests, format, regenerate, checks) happens before a land, by the producing domain's doctrine
> docs/platform/land/spec.md:132 - gate codes including land-test-unrunnable are retired with the split
> docs/platform/land/spec.md:164 - 2026-12-16 decision: land becomes a trunk transaction only, after the item was created on 2026-12-15
> apps/fgos/src/wiring/land.rs:85 - --test is refused with flag-retired before the land runs
> packages/land/rust/src/land.rs:2188 - a paths land syncs the target, including land-target-ahead, before it commits
> packages/git/rust/src/driver.rs:5573 - the Git door runs the pre-commit hook for a commit
> .githooks/pre-commit:812 - the census check is a pre-commit refusal and the hook returns at the first refusal
> domains/coding/AGENTS.md:40 - fgos coding verify stops at the first check that fails
> .fgos/config.yaml:390 - cargo fmt --check is one of verify.checks; the census is only written by verify.regenerate.run (line 336)

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer
> 
> 
> # Why
> 
> On 2026-12-15 a 9-file paths land took 7 attempts over about two hours. Each run refused for one reason, and each refusal came after about 10 minutes of gates: cargo fmt, then the git one-door census (checked only by the pre-commit hook, after every gate was already green), then --test rejecting a .rs path (land-test-unrunnable), then land-target-ahead from another session's unpushed commit. Every one of these is a check that takes seconds. Recorded as friction class land-cheap-checks-run-after-heavy-gates.
> 
> # Done when
> 
> Before any heavy gate starts, fgos land runs the cheap checks (formatting of the changed files, the git census, --test paths it can run, target ahead of origin, plus the pre-commit checks it will meet at commit) and answers every failing one together, each with its repair command. A land whose only fault is one of these is refused in seconds, not after the gates. A test owns the behaviour.
> 
> # Notes
> 
> Related: p-rkgx7up3bt (stale cargo artifacts in the shared target turned the same land red twice) and the friction flaky-timing-test-attempt-lock-handover (a wall-clock test in the execution-engine gate failed once under load).

**Open point**

> Which outcome the item should have now: (A, recommended) retarget it to the pre-land step, so `fgos coding verify` runs every seconds-long check (formatting, and the git census if wanted) before the affected tests and reports all failures together with repair commands, leaving land unchanged; (B) close it as covered by the split that made land a trunk transaction only, leaving format enforcement on unverified lands to other rows; or (C) put cheap checks back inside fgos land, which reverses the settled decision that land runs no command. Scope: this item only.

Source: p-ecofaploih
