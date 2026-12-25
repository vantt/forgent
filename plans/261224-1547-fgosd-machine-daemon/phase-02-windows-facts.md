# Phase 02: Windows facts: can a normal user's task keep it alive

Section 7 of the discussion: these must be tried before Windows code is written. Serves criteria 2, 9, 13, 14.

## Inputs

- Discussion section 3 (F3, A6, A7) and section 7; `.github/workflows/platform-probe.yml`.
- Microsoft's Task Scheduler schema pages for `LogonTrigger`, `Repetition`, `MultipleInstancesPolicy`, `ExecutionTimeLimit`.

## Files it may write

`tools/platform-probe/windows-logon-task.ps1`, `.github/workflows/platform-probe.yml`, and the report in this plan's `reports/`.

## Steps

1. The script creates a throwaway standard user (no administrator group) and, as that user, registers a task from XML: at
   log-on, repeated every minute, ignore a new start while running, `LeastPrivilege`, no time limit, both battery flags off.
2. It answers with evidence, one JSON line each:
   - F-a: may a standard user register, read back, run and delete this task without elevation?
   - F-b: when the task's program is killed, exits by itself, or the task is ended, do processes it started live on? Try a
     child started with the flags of phase 1. Is the task started again within 90 s in each case? In particular: kill only the
     parent while the child lives; does "ignore while running" then block the new start?
   - F-c: which start flags leave a console program and its console grandchild without a visible window (enumerate the
     session's windows)? Say so if the machine has no interactive desktop to judge it on.
3. It deletes the task and the user in a `finally` block.
4. Add a `windows-logon-task` job to the workflow, run on a push that changes the script and on manual start; upload the JSON.
5. Tell "not permitted" apart from "no log-on session on this machine to test in"; the second is not a no. If the log-on trigger
   cannot fire there, run the task by hand and say so.
6. Write `reports/windows-facts.md`: each fact, the evidence, the run id, and what remains for a real desktop.

## Verify

The job is green and the report answers F-a, F-b and F-c with evidence. **If F-a fails, or no way keeps children alive in F-b,
stop the Windows part and ask the owner** (discussion sections 3 and 7). If a living child blocks the restart of the task and no setting
avoids it, that is the same stop. Ending the task may kill children: the design never
ends it, so that answer alone is not a failure. F-c "no desktop to judge" is not a failure either; criterion 13 covers it.

## Rollback

Delete the script and the job. The machine used is discarded by GitHub.
