# Live check after the release (criterion 8)

Lead `head:lead-forgent-261130-0840-confin-501d8`, 2026-11-30 13:40 (Asia/Saigon). Release activated by the
supervisor from main `ac53353c1a` (contains `9699e6b759`): activation `act_000001a22b1c3004`, artifact
`sha256:1aa76b93e3c8…`.

## Widen with two paths from a real confined lead: passed

`fgos supervisor widen 261130-0840-confined-heads-use-write-doors --phase 8 --path …/reports/live-a.md --path …/reports/live-b.md --criterion 8`
returned ticket `c-388255-1796020040388` at once (the call went through the request socket, where before this plan it
ran locally in the cage and failed `lock-unavailable` on the merge slot). Ticket result `done`, `added` lists both
paths, one commit on main: `3620b1e34f` ("widen phase 8 footprint by …/live-a.md, …/live-b.md for criterion 8").

## Supervisor-to-lead mail: not provable from this seat

`fgos mailbox inbox` from this lead answers "This session has no mailbox address yet; it gets one at its first hook."
Identity holds the seat bound at 06:27:20 (after activation) with `cli: claude`, but its `cliSession` has no agent pid
or start time and no mailbox name, so the host cannot register a name.

Cause: this seat started at 08:46, before the release. Process 1 of its sandbox is `fgos internal gate` of the old
release (`sha256:02d807bba6f5`), and every release path in its assignment `head-lead-forgent-261130-0840-confin-501d8-1`
names that release. The run supervisor that serves its request socket is that old binary, and the agent bind
(`identity_bind`, which records the agent pid for every CLI) is native code inside it. The `fgos` client and the host
verbs it forwards resolve through the activated shim, which is why the widen passed and the mail bind did not.

So criterion 8's mail half needs a lead whose session (gate and run supervisor) started after the activation. A
defensive change that re-binds an entry with no agent pid was written on branch
`confined-heads-use-write-doors/p08-mail` (`e47bbd5467`) and is not landed: it adds a mechanism for a failure the stale
supervisor already explains (rule RUL104). It is reconsidered only if a fresh seat shows the same shape.

## Supervisor-to-lead mail after rotation: passed

2026-11-30 14:12 (Asia/Saigon). The lead was rotated onto the active release as session `claude-tzel@fg-server2`.
At its first hook it was bound with mailbox name `forgent-claude-0d`; the old seat never got a name. The supervisor
(`forgent-claude-40`, `claude-f6jt@fg-server2`) sent the live-check mail to the lead's role
`head:lead-forgent-261130-0840-confin-501d8`. The role resolved to this seat. `fgos mailbox inbox` from the confined
lead listed `12c5edec59c5164a message from=forgent-claude-40 state=recorded offers=0`. The mailbox hook then drained
it into the session on the same call (attempt 1), with body "lead:SUPERVISOR live mail check for plan 261130-0840
criterion 8, 2026-11-30 14:12; no action needed beyond recording receipt."
`fgos mailbox status` showed the same item as the one pending item for `forgent-claude-0d`.

This confirms the cause recorded above: a seat whose gate and run supervisor started after the activation is bound
and reachable. The re-bind change on `confined-heads-use-write-doors/p08-mail` (`e47bbd5467`) is not needed and is
not landed.
