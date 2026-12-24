# Windows facts: a standard user's log-on task

**Result: all three facts are answered and nothing triggers the stop rule.** One design point is open (F-c: the task's
own program must not be a console program).

Evidence: GitHub Actions run 51625122375 (`platform-probe`, job `windows-logon-task`, commit 8ac1838799), artifact
`windows-logon-task` (one JSON line per answer; GitHub expires artifacts, so the answers are copied here). Script:
`tools/platform-probe/windows-logon-task.ps1`.

Machine: Windows Server 2025 Datacenter, build 26100. The script made a new local user (not in Administrators, medium
integrity) and logged it on through Remote Desktop to the same machine, so the tasks ran in a real interactive session
(session 1) and the log-on trigger itself started the program. No stand-in was used.

## F-a: may a standard user handle the task without elevation? Yes

As that user, each with exit 0: `schtasks /Create /XML` (log-on trigger naming the user itself, `InteractiveToken`,
`LeastPrivilege`), `/Query /XML`, `/Run`, `/End`, `/Delete`.

Read back: `Interval PT1M`, `MultipleInstancesPolicy IgnoreNew`, `ExecutionTimeLimit PT0S`, both battery flags
`false`, `LogonTrigger` present. `RunLevel` is absent from the read-back XML (`LeastPrivilege` is the schema default),
so a check must treat absent as `LeastPrivilege`.

Without a log-on session, `/Run` still answers exit 0 but nothing starts: event 332 "did not launch ... because user was
not logged on". That is "no session", not "not permitted". A successful `/Run` is therefore no proof that the program runs.

## F-b: do started processes live on, and is the task started again? Yes, both

| How the task's program stopped | Children and grandchildren | New instance after |
|---|---|---|
| killed (parent only) | all alive | 60.3 s |
| exited by itself (code 0) | all alive | 60.4 s |
| `schtasks /End` | all alive | 59.5 s |

- "All" is eight processes: child and grandchild for the flag sets `CREATE_NO_WINDOW|NEW_PROCESS_GROUP` (phase 1),
  `DETACHED_PROCESS|NEW_PROCESS_GROUP`, no flags, and `CREATE_NEW_CONSOLE|NEW_PROCESS_GROUP` hidden.
- `IgnoreNew` did not block the new start while those processes lived.
- The task's processes are in a job with limit flags `0x0`: no kill-on-close and no breakaway.
  `CREATE_BREAKAWAY_FROM_JOB` fails with error 5 (access denied), so nothing started from the task may ask for it.
- The restart came from the log-on trigger's one-minute repetition (event 119, "due to user ... logon").

## F-c: which start flags show no window?

Judged inside the user's session by each process's own console window (`GetConsoleWindow`, `IsWindowVisible`) and the
list of visible top-level windows. Windows Terminal hosted the consoles after the first start.

| Start flags of a console child (grandchild started with no flags) | child | grandchild |
|---|---|---|
| `CREATE_NO_WINDOW\|NEW_PROCESS_GROUP` | no window | no window |
| `CREATE_NEW_CONSOLE` with `SW_HIDE` | hidden | hidden |
| `DETACHED_PROCESS\|NEW_PROCESS_GROUP` | no window | **visible window** |
| no flags, from a parent without a console | **visible window** | **visible window** |

- **A console program as the task's program shows a visible window** for as long as it runs. No task setting tried here
  hides it (none beyond the list in F-a was set).
- A program built for the Windows GUI subsystem, started by the same kind of task, has no console and no window; its
  children behave as in the table.
- So phase 1's flags and its `spawn_detached` change are confirmed. What the task starts must additionally be a
  GUI-subsystem program (or an equivalent windowless start), else criterion 13 fails on a real desktop. Phases 4 to 6
  should settle which.

## What remains for a real desktop (criterion 13)

- Windows 10/11 client, physical console, log-off and log-on again or a reboot: only Server 2025 over a loopback Remote
  Desktop session was measured.
- That no window flashes, by eye: the probe read window state six seconds after start, it did not watch for a flash.
- Battery behaviour: the two flags were read back, never exercised.
- A company machine whose policy restricts task creation was not tried.
