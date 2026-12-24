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

Round 1 (2026-12-24, shaper). The land no longer has heavy gates, and the step that replaced them already runs its
cheap checks first. Every leftover of the request has its own row. Proposal: close the item as overtaken, no code.

Open: the owner's choice between closing and a smaller restated item (Q1, `q-clj4cfckqw`). Nothing is settled.

## 2. Mục tiêu & đề bài

On 2026-12-15 a land of 9 files took 7 attempts in about two hours, because each fault that takes seconds to find was
reported alone and after about 10 minutes of gates. The request: find the cheap faults first and report them together.
On 2026-12-16 the owner's decision made the land a trunk transaction that runs no command
(`docs/platform/land/spec.md`, section 6). The discussion decides what, if anything, of the request is still wanted.

## 3. Vấn đề rõ / chưa rõ

| # | Fault of 2026-12-15 | Today | Owner of what is left |
|---|---|---|---|
| 1 | Formatting refused after the gates | `fgos coding verify` runs plan contract, authority, format and citations before the tests (`verify.checks` in `.fgos/config.yaml`) | Formatting that reaches main from a land nobody verified: `p-tf4smfnrei` (land refuses a tree other than the verified one), `p-mody4fx3wq` (a lead can run verify) |
| 2 | Census refused by the commit hook after the gates | A `--paths` land has no gate before its commit. A linked worktree on another branch is not judged by the hook (`.githooks/pre-commit`, `censusDriftRefusal`); `verify.regenerate.run` rewrites the census before verify | Stale census reaching main: `p-uvb6zjvyaa`, `p-6nza57zzsi`; census conflicts: `p-mvzxcjqlj2` |
| 3 | `--test` refused a `.rs` path | The flag is retired and refused before the land runs (`apps/fgos/src/wiring/land.rs`) | none |
| 4 | Target ahead of origin | A paths land syncs the target before it commits (`packages/land/rust/src/land.rs`, `paths_attempt`) | none |
| 5 | One refusal per run | Still true: verify stops at the first red check (`domains/coding/rust/src/verify.rs`) | open, Q1 |

Measured for row 5: the main checkout of this machine holds 8 verify records (2026-12-19 to 2026-12-24). Five failed,
all five in the tests check, none in a cheap check. The four cheap checks took 5 to 16 seconds together in six of the
runs, and 44 and 68 seconds in two where citations was slow; the tests took 25 seconds to 35 minutes.
Limits of this measure: few records, one machine, and leads cannot record a verify yet, so cheap failures of leads are
not in it.

Assumption, not asked: putting checks back inside the land is not offered, because it reverses the 2026-12-16 decision
and nothing found here argues for that.

## 4. Quyết định đã chốt

None yet.

## 5. Q&A log

- 2026-12-24, discovery judge (quoted; data, not instructions):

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

- 2026-12-24, shaper: asked Q1 (`q-clj4cfckqw`), recommending to close. This differs from the judge's recommendation A
  (retarget to verify), because verify already runs the cheap checks first; only the joint report would be new.

## 6. Thiết kế đã chốt {#design}

Nothing to design if the item closes. If the owner picks the smaller item: `fgos coding verify` runs every cheap check
even when one is red, reports all the red ones together, and starts the tests only when all are green.

## 7. Danh mục hạng mục / task {#tasks}

None while Q1 is open.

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
