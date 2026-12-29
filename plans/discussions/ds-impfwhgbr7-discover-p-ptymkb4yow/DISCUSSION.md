---
id: ds-impfwhgbr7
title: "Discovery: agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale…"
status: paused
source:
  - p-ptymkb4yow
created: 2026-12-24
case: wf-run-1798134210370-a15e0c06
---

# Discovery: agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale…

discussion: open

## Hand-off

- Exit: pause; nothing goes to a planner. The owner chose to close the row (`q-2tcffive5q`, 2026-12-28).
- Outcome: `p-ptymkb4yow` is set `wontfix`. The reported failure is no longer seen in runs through fgOS; nothing was delivered.
- Non-goals: no code or config change, no `--new-project` flag, `p-ufgicxjfij` stays open.
- Known remainder, accepted by the owner's choice: nothing guards against this failure. If a later agy version brings it
  back, open a new row.

## 1. Trạng thái hiện tại

Finished (2026-12-28). A re-measure on real December runs no longer shows the failure, and the owner decided to close
the row without building anything. No open point, no plan needed.

### Discovery's report

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise about config is out of date (the gemini executor now ships agy-herdr-bwrap with --new-project and agy-cli-bwrap without it; neither gets --add-dir from fgOS). Whether the headless agy-cli-bwrap still resolves relative paths in a scratch directory cannot be decided from the repository.

**Open: the missing point**

> A live measurement, on the installed agy version, of where headless `agy -p` resolves a relative path when spawned in a linked worktree under the current agy-cli-bwrap arguments, with and without --new-project. Records disagree: 2026-08-17 says --new-project fixes it; the later P05.2 work says it compounds it and only absolute paths work. If it still fails, the remedy follows from that result (add --new-project to agy-cli-bwrap, or require absolute paths in agy prompts); if it does not, the item can close. The related row p-ufgicxjfij already asks for one real agy-cli-bwrap writer run and could carry this measurement.

**Evidence**

> plans/backlog/p-ptymkb4yow-agy-p-headless-print-mode-ignores-the-invoking-os-process-cwd-entirely-and-defaults-to-a-stale.md:16 - P05.2 update: relative-path defect still real; absolute paths in the prompt work
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:302 - tsk-31d is to be decided by re-measuring agy -p cwd behaviour; confinement may now mask it
> docs/history/agy-cwd-fidelity/RESEARCH.md:56 - 2026-08-17, agy 1.1.13: -p without --new-project ran in the scratch directory, with it in the spawn cwd
> docs/platform/agent-coordination/verification/architecture-advisory-panel/index.md:99 - --new-project dropped from agy-bwrap because it was found to compound tsk-31d
> core/config-standard/runner.yaml:237 - agy-herdr-bwrap passes --new-project
> core/config-standard/runner.yaml:260 - agy-cli-bwrap args are --settings, -p, --model: no --new-project and no --add-dir
> packages/execution/engine/src/assignment_runner/terminal_args.rs:68 - fgOS adds --add-dir only for claude, never for agy
> docs/platform/runner/decisions/h-36d872fbb0e5.md:2011 - a headless agy-cli-bwrap --writes run in a scratch project created the requested file; the record does not say whether the path was relative or which directory agy resolved
> plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md:52 - a real agy-cli-bwrap writer run in a worktree is still owed; --new-project to be added only if it fails without it

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| 1 | Does headless agy, run through fgOS, still work in the wrong directory? | Not seen any more: 102 of 102 finished runs whose brief names no directory path reported the right directory, 23 of them after the agy update of 2026-12-24 | round 1, run records of 11 to 24 December on one machine, as stated in `q-2tcffive5q` |
| 2 | Why did it stop? | Inferred, not proven: fgOS now gives each run its own home directory, so agy has no old workspace to fall back to | `q-2tcffive5q` |
| 3 | agy typed by hand outside fgOS, and other machines | Not checked | `q-2tcffive5q` |
| 4 | Close the row, or add `--new-project`? | Clear: close it, build nothing | owner answer to `q-2tcffive5q` |

Round 1 ran on fg-server and its own notes are not on this branch. Points 1 to 3 are taken from the text of
`q-2tcffive5q`, which holds that round's result; the count was not repeated in round 2.

## 4. Quyết định đã chốt

- 2026-12-28, owner (`q-2tcffive5q`): close `p-ptymkb4yow` without building anything, and stop this discussion.

## 5. Q&A log

- 2026-12-24, round 1 (on fg-server): asked `q-2tcffive5q`: A close the row, build nothing (recommended), B add
  `--new-project` with one test.
- 2026-12-28, round 2 (on fg-server2): owner answered `q-2tcffive5q`: "Đóng việc, không xây gì" (option A).

## Source item, as discovery received it

**Outcome (the item as written)**

> agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale…
> 
> 
> # Why
> 
> UPDATE (P05.2, still real, not closed): the underlying defect is confirmed unchanged -- agy -p genuinely ignores OS-level cwd for RELATIVE path resolution, defaulting to a stale internal scratch workspace regardless of confinement. But a live retest found a real, usable workaround: when given ABSOLUTE paths directly in the prompt (both for reading a file and for writing its own result file), agy correctly follows them -- read a real file's exact content via absolute path, wrote a probe file into a bwrap-writable exception via absolute path, and was correctly blocked (read-only filesystem, reported honestly) from mutating a repo via absolute path. So the defect is specifically agy's own RELATIVE "current directory" resolution, not its file I/O in general.
> 
> Practical consequence for any caller: any dispatch prompt built for agy (agy-cli/agy-herdr/agy-bwrap) must use absolute paths throughout -- objective text, context refs, everything -- never assume relative-to-cwd resolution will work, even though the OS-level cwd is set correctly (confirmed via run.json's own cwd field). A prompt written assuming ordinary relative-path CLI conventions (as every other registered executor here correctly supports) will silently operate on the wrong directory for agy specifically.
> 
> Original description retained below for the still-unfixed underlying defect (agy-cli/agy-herdr's own args templates still declare no absolute-path convention or --add-dir at all):
> 
> agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale internal scratch workspace (observed: ~/.gemini/antigravity-cli/scratch, containing a leftover file from an unrelated prior probe) instead of the directory it was actually spawned in. Confirmed with BOTH an unconfined agy -p call and a bwrap read-only-mounted confined call from the same real git repo directory -- identical wrong behavior in both, so this is not a sandboxing side effect, it is agy's own default workspace resolution. This directly affects the already-registered executors.agy-cli / executors.agy-herdr (.fgos/config.json), which rely on relative-path prompts working via OS cwd -- a real risk for any existing caller that has not already worked around it by using absolute paths.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-31d
> old status: todo
> kind: bug
> deps: none
> refs: none

**Open point**

> A live measurement, on the installed agy version, of where headless `agy -p` resolves a relative path when spawned in a linked worktree under the current agy-cli-bwrap arguments, with and without --new-project. Records disagree: 2026-08-17 says --new-project fixes it; the later P05.2 work says it compounds it and only absolute paths work. If it still fails, the remedy follows from that result (add --new-project to agy-cli-bwrap, or require absolute paths in agy prompts); if it does not, the item can close. The related row p-ufgicxjfij already asks for one real agy-cli-bwrap writer run and could carry this measurement.

Source: p-ptymkb4yow
