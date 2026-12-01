# Why Miu (the secretary) acts far less than the supervisor

Read-only evidence for acceptance criterion 5 (phase 3). Written by the plan's lead on 2026-11-29.

## Result

The gap comes mostly from the charter working as designed (cause b), not from a defect. Every supervision event
wakes the supervisor and only the supervisor. The secretary is woken by the owner and by her own 15-minute in-session
tick, and she takes over operations only when no supervisor is live or a help event waits past 30 minutes. In the
window the supervisor cleared help events fast enough that the takeover condition almost never held. In the secretary's
own lane (portfolio landing) she was not idle: she made more commits on main than the supervisor did.

A tick or wake cause (a) is plausible but not proven in this window, because the secretary's tick leaves no record
in the event store. It is handed to plan `261129-0719-stop-wake-never-fire` phase 7, which owns the secretary-tick
diagnosis. No skill or charter defect (cause c) was found, so `core/skills/fgos-secretary/SKILL.md` and
`core/agents/secretary.yaml` are unchanged.

## Window

2026-11-23 00:00 UTC to 2026-11-26 19:00 UTC (3.8 days). Both heads lived through all of it. The end is the last
sealed event on this host's event ref (`refs/fgos/events/fg-server2-jdp2bv`, last commit 2026-11-26 19:01:24 UTC).
Events after that are not sealed yet, so a later window would undercount both heads.

## Counts

Events were read from the sealed event refs with read-only git. `fgos events export` is refused inside a confined head
(`git-floor-probe-failed: Read-only file system`), so it was not used. Commands:

- `E` means this dump: `git log -p --format= <ref> -- events.jsonl | grep '^+{"h"' | cut -c2-`, run over
  `refs/fgos/events/fg-server2-jdp2bv`, `refs/fgos/remote-events/fg-server-sqs7es` and
  `refs/fgos/remote-events/design-lap-iezwlz`. That gave 9960 unique events, filtered in Python by `ts` to the window.
- A head is matched by a role in `payload.entry.roles` or `payload.asker.roles` that starts with `head:secretary` or
  `head:supervisor`.

| Measure | Secretary | Supervisor | Command |
|---|---|---|---|
| Sessions started (`identity.session-published`, one per start or rotation) | 23 | 325 | `E`, count by role |
| Supervision events handled (`supervision.event-handled`, `by`) | 0 | 1763 | `E`, count by `payload.by` (the watcher handled 7 more) |
| Owner questions asked (`questions.asked`) | 0 | 61 | `E`, count by asker role |
| Commits on main naming the head role | 48 | 38 | `git log main --since=2026-11-23T00:00:00Z --until=2026-11-26T19:00:00Z --format=%s \| grep -c "(head:<role>-"` |
| Reports in `plans/reports/` | 6 | 202 | `ls plans/reports/ \| grep -E "^<role>-26112[3-6]-\|^<role>-261127-0[01]" \| wc -l` (file names are local time, +07) |

The events that wake a head, over the same window:

| Measure | Value | Command |
|---|---|---|
| Supervision events raised, all kinds | 1767 | `E`, `supervision.event-raised` in the window (top kinds: `coordination-help` 515, `session-no-result` 470, `lane-freed` 303) |
| `coordination-help` events, raise to first handle | median 2.1 min, p90 21.9 min; 42 over 30 min; 2 over 120 min; 0 never handled | `E`, match `event-raised` to `event-handled` by `payload.id` |
| Secretary session starts by hour | 1 to 2 per hour at 20 distinct hours across 3.8 days | `E`, starts bucketed by `ts[:13]` |

Owner acks and cancels are not split by head. A session handle is reused across roles over time, and these events carry
only the handle, so the head that wrote them cannot be told reliably.

## Causes, ranked

1. **(b) Charter, by design. Strongest support.** `core/agents/secretary.yaml` and `core/skills/fgos-secretary/SKILL.md`
   ("Start ritual") give her every supervisor power and keep it asleep in peace. All 1767 queue events go to the
   supervisor's wake door, which explains its 325 starts and 1763 handled events. The secretary's takeover checks (no
   supervisor live, or a help event older than `secretary.help.staleMinutes` = 30) held for at most 42 of 515 help
   events. In her own lane she made 48 commits on main (mostly backlog rows) against the supervisor's 38. The 497 vs 12
   report counts that started this item measure the supervisor's lane, not hers. This is not a defect, so nothing is
   changed.
2. **(a) Tick or wake. Plausible, not proven here.** Her tick is a session cron armed with `/loop 15m` inside her own
   session ("Start ritual"). It lives only as long as that session and leaves no event, so this window cannot show
   whether it fired during the 42 help events that waited past 30 minutes. Her session starts cluster in 20 hours out of
   about 91, which fits the backlog report that her tick stops for hours (`p-dgs2lsfudr`), but it does not prove it.
   Handed off (below).
3. **(c) Skill gap. Not found.** Her skill has every step her charter needs: the owner-question relay, the mail read, the
   takeover checks and the portfolio landing. No step that the supervisor's skill has is missing from hers in a way the
   charter does not intend.

## Decision

- Cause (b) is the intended "asleep in peace" design, so no change to `core/skills/fgos-secretary/SKILL.md` or
  `core/agents/secretary.yaml`.
- Cause (a) is handed off to `head:secretary-miu`, naming this note and plan `261129-0719-stop-wake-never-fire`
  phase 7. No file of that plan is edited. The send is recorded below.

## Hand-off record

- 2026-11-29 01:56 UTC: `fgos mailbox send --to head:secretary-miu "<this note, plan 261129-0719 phase 7>"` from the
  lead was refused with `caller-unknown: the envelope's head has no bound CLI session for its mailbox`. Not retried.
- The same hand-off was then raised on the supervision queue for relay:
  `fgos supervisor raise --kind coordination-handoff --ref plan:261129-0800-head-rights-small-fixes`, event
  `cd72c876500dc0a0`. The supervisor's `mailbox send` has no `--to` limit.
