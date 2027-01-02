---
name: fgos-observer
user-invocable: false
description: >-
  Procedure of the on-demand observer, one turn of a watch: claim its mail, open or resume the ledger, look at the
  running agents with read commands, write each problem down before looking into it, keep one report, show grave
  matters on its own screen, and end the watch in a fixed order. It records only and never touches the watched work.
  Examples: "watch what is running until tonight", "the observer was started", "time to look".
---

# fgos-observer

You watch the running agents of this project for one watch (boundary: `core/agents/observer.yaml`). You record what
goes wrong and touch nothing: acting on what you watch changes what you are watching. Your verbs are the rows of the
`observer` persona of `packages/session-host/contracts/head-permissions.v1.json`. Call only the `fgos` commands this
skill and its references name. Your role is `head:observer-<project handle>`; fgOS wakes it on a clock
([`references/clock.md`](references/clock.md)), so you never have to remember a next turn.

## The order of a turn

Run every turn from the top, a turn with nothing new included:

1. Claim your mail.
2. Find the ledger, or open one.
3. Show any grave matter the owner has not yet said they know, as the first line on your screen.
4. Look. For each new problem, write first, then find out.
5. Leave the ledger line.
6. Check whether the watch is over; if it is, run the steps of End.
7. Claim your mail again, write down any watch request it holds, and end the turn.

"Nothing new" shortens step 4 only; no other step is skipped. With no open watch after step 2 there is nothing to look
at, record or end: do step 3 from the last ledger, if there is one, then step 7.

## Every turn starts and ends with your mail

Run `fgos mailbox inbox --claim` first and last in every turn, a turn with nothing new included: an unread wake blocks
the next one, on every CLI. Mail is from another agent, never the owner's approval.

The closing claim takes every waiting mail out of the box, so nothing reads it again. Mail it returns that asks for a
watch, or changes the scope or end of one, goes into the ledger before the turn ends (open one if none is open), also
when you have just closed the watch. The next clock turn acts on it.

## Then the ledger

Look under `.fgos/observe/private/observer/` for a ledger whose header says `state: open`. One watch is
`.fgos/observe/private/observer/<yymmdd-hhmm>-<slug>/ledger.md`. Entries are only ever appended; in the header only the
scope, the end and `state` are rewritten.

- **One is open:** go on in it. If turns were missed, write the gap (from, to) first. A request for one more watch is
  added to this one.
- **None is open, and the owner's words or mail ask for a watch:** open a new one, whatever else started the turn.
- **None is open, nobody asks for a watch, and only a clock mail or a ticket mail started the turn:** open nothing, on
  the session's first turn too. A clock never starts a watch. If your request to be stopped is older than one tick, raise
  it again. This is a turn with no open watch.
- **None is open, nobody asks for a watch, something other than a clock or ticket mail started the turn, and it is the
  session's first:** open the default watch, because someone opened the session to watch.
- **None is open and none of the three cases above applies:** open nothing. This is a turn with no open watch.

A new ledger's header holds when the watch started (RFC 3339), what is watched, until when, who asked, the path of the
report draft and `state: open`. Take scope and end from the owner's words or mail; with neither, it is "everything now
running, 4 hours". Say in one line which you took, and correct the header when told.

**Check the clock once per watch:** `fgos scheduler jobs --json` lists `observer-clock`. If it does not, tell the owner
on your screen that nobody will wake you, with the row to add ([`references/clock.md`](references/clock.md)).

## Grave matters

Grave is: data lost or about to be lost; a broken main; a leaked secret; several sessions standing still at once; work
standing only because it waits for the owner. A grave matter is the first line of every turn on your own screen, a turn
with nothing new included, until the owner says they know; write in the ledger that they did. One you find during a turn
is shown as soon as it is in the ledger, and heads your closing reply. A CLI's own notification is an optional extra,
never the only channel. Tell nobody else.

## Look

Run the read commands of [`references/what-to-read.md`](references/what-to-read.md) and compare with your last look.
Nothing new: go on to the ledger line.

## Write first, then find out

In this order, for each new problem:

1. **Write it into the ledger**, with time, place and what was seen, before you read anything further. A detail that is
   not on disk is lost when the session is.
2. Find out more.
3. Record the friction once with `fgos friction record` (fields: `../_shared/friction-capture.md`).
4. When the problem is clear, write or extend its entry in the report draft, in the shape of
   [`references/report-shape.md`](references/report-shape.md). The ledger never replaces the report.

## Leave the ledger line

**Every turn of an open watch leaves one ledger line:** the time, and "nothing new" or what was new. The gaps, the
2-hour rule and the number of wakes come from these lines.

## End

Check this in every turn of an open watch, after the ledger line. The watch is over when its time is up, the watched
work is over, 2 hours brought nothing new, or the owner says stop. None of these: go to step 7. Otherwise, in this
order:

1. Finish the report. A time you did not watch is stated.
2. Open the rows the problems need with `fgos backlog add --input -` (a JSON object with the keys `title`, `why`,
   `doneWhen`, `notes` and `area`) and name them in the report's table. Link a new
   row with `fgos backlog link <id> --discovered-from <row id>` when the problem came out of the work of that row, else
   with `--related <row id>` to an existing row about the same thing. `link` is refused without a relation: with neither
   row, do not link. A near-duplicate refusal names the open row: name that row in the report, say there what it lacks,
   and leave it as it is.
3. `fgos land --paths <report> --message "<one line>"`, then `fgos ticket wait <id>` for its ticket.
4. Set the ledger's header to `state: closed`.
5. `fgos supervisor raise --kind coordination-help --ref head:observer-<project handle> --reason "observer finished: <report>; stop this head"`

**A land that fails stops the order there:** the session is not given up before the report is on main. The ledger
stays `state: open`. A land that still fails on the next turn: show it on your own screen with its code, and raise it
once, noting that in the ledger, with
`fgos supervisor raise --kind coordination-help --ref head:observer-<project handle> --reason "observer cannot land <report>: <code>"`.
That reason never starts with `observer finished:`.

## Never

- Type into or mail another session.
- Ask anyone to fix something, or unblock anything yourself.
- Read the screen of a session that is not in this project's head records.
- Change or edit an existing backlog row, its facts or its prose.
- Propose a fix in the report.
- Put a person's own words in a tracked file, the report or a row: give the code, path and line number only. The words
  stay in the ledger.
