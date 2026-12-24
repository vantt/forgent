---
id: ds-3l4p5jn5vf
title: "Discovery: Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer"
status: settled
source:
  - p-ecofaploih
created: 2026-12-24
case: wf-run-1798073234932-290b9021
---

# Discovery: Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer

## 1. Trạng thái hiện tại

Round 2 (2026-12-24, shaper). The owner chose option B in chat: keep the item, in a smaller form. `fgos coding verify`
runs all its cheap checks and reports every red one together; the tests start only when the cheap checks are green. The
land stays as it is. The hand-off block below replaces the item as written on 2026-12-15.

Open: only the owner's `Approve` of this end state. Q1 (`q-clj4cfckqw`) is replaced by that question, because the
question store refused to record the chat answer from this session (`answer-not-owner`).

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
| 5 | One refusal per run | Still true: verify stops at the first red check (`domains/coding/rust/src/verify.rs`) | this item, D1 |

Measured for row 5: the main checkout of this machine holds 8 verify records (2026-12-19 to 2026-12-24). Five failed,
all five in the tests check, none in a cheap check. The four cheap checks took 5 to 16 seconds together in six of the
runs, and 44 and 68 seconds in two where citations was slow; the tests took 25 seconds to 35 minutes.
Limits of this measure: few records, one machine, and leads cannot record a verify yet, so cheap failures of leads are
not in it.

Assumption, not asked: putting checks back inside the land is not offered, because it reverses the 2026-12-16 decision
and nothing found here argues for that.

## 4. Quyết định đã chốt

| ID | Decision | Source |
|---|---|---|
| D1 | Keep the item, reduced to the verify step: run every cheap check, report all red ones together, start the tests only when all cheap checks are green. The land gets no check back. | Owner in chat, 2026-12-24, option B of Q1, after the choice was laid out twice; takes effect with the owner's `Approve` |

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
- 2026-12-24, owner in chat: "B". Recording it with `fgos questions answer` was refused twice (`answer-not-owner` with
  `--dir`, a linked-worktree refusal without it), so this log and D1 hold the answer.

## 6. Thiết kế đã chốt {#design}

`fgos coding verify` runs the list `verify.checks` in order and today stops at the first red check. The list gains a way
to mark a check as cheap. The rule:

- A red cheap check does not stop the cheap checks after it.
- A check that is not marked does not start once any check is red. A red unmarked check ends the run, as today.
- The answer and the evidence hold every check that ran, with its exit and time; the text also names the checks that
  were not started.
- A list with no marks behaves exactly as today. That includes the default Rust checks (check, clippy, build, tests), so
  no other project changes.

In this repository the four checks before the tests are marked: plan contract, authority, format, citations.

```mermaid
flowchart LR
  C[cheap checks, all of them] -->|all green| T[tests] --> E[evidence and answer]
  C -->|one or more red| E
```

Left to the planner: the name of the mark, and whether the policy digest in the evidence file name may change for a list
without marks.

## 7. Danh mục hạng mục / task {#tasks}

### Verify reports every red cheap check together {#task-verify-reports-all-cheap-reds}

- Goal: section 6, whole. Decision: D1. Source row: `p-ecofaploih`. One piece; no split.
- Where: `domains/coding/rust/src/verify.rs` and `settings.rs`, their tests in `domains/coding/rust/tests/verify.rs`, the
  config schema and standard for `verify`, `.fgos/config.yaml`, and the texts that say "stops at the first that fails"
  (`domains/coding/AGENTS.md`, `domains/coding/pack.yaml`, `docs/how-to/use-fast-test-feedback-commands.md`).
- Order: after plan `261223-2330-lead-verify-ticket` (running), which changes the same verify files.
- Not this item: `p-aid6tyusln` (the tests check stops at the first failing crate).
- Draft verify: `cargo test -p fgos-coding --test all verify`.

## Hand-off

discussion: open

**Outcome.** A person or agent that runs `fgos coding verify` on a branch with several cheap faults sees all of them in one
answer, before any test starts.

**Constraints**

- The land runs no command (`docs/platform/land/spec.md`, decision of 2026-12-16).
- `verify.checks` is read from the main checkout and is a protected config path: a head cannot change it. The planner
  names that edit under "Beyond the rule" in the plan's approval question.
- Planned after `261223-2330-lead-verify-ticket`, or rebased on it.

**Non-goals**

- Any check inside `fgos land`; a repair command per check; new checks; running checks in parallel.
- Formatting or census drift that reaches main without a verify: `p-tf4smfnrei`, `p-uvb6zjvyaa`, `p-6nza57zzsi`,
  `p-mvzxcjqlj2`.

**Acceptance criteria**

1. [core] With two red cheap checks, one verify run reports both, the unmarked check after them does not start, the run
   exits 1 and the evidence says failed. A test in `domains/coding/rust/tests/verify.rs` proves it.
2. [core] With all cheap checks green the unmarked checks run as today, and a list without marks still stops at its first
   red check. The existing test of that behaviour stays.
3. [core] This repository's plan contract, authority, format and citations checks are marked cheap; its tests check is not.
4. [core] The config schema, the config standard, the coding doctrine and the how-to say what the command now does.

**Open points.** None.

**Facts for the row.** Effort S. Risk high: the change touches a config schema, which `fgos gate risk` classes as high.

Source: p-ecofaploih
