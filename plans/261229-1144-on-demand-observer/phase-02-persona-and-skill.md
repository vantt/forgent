# Phase 2: Persona, skill and the words of the others

Capability: `code:implement`. Decisions: D1, D3, D7 to D11, D14, D15, D17, D18. Criteria 1, 3, 4, 6, 7, 8, 10.

## Inputs

- The discussion §3 and §6; `plan.md`, "Facts found while planning" and "Approach".
- `core/agents/coach.yaml`, `core/skills/fgos-coach/SKILL.md` (shape), `core/skills/_shared/{head-mail,friction-capture,head-doors}.md`,
  `core/skills/fgos-authoring/SKILL.md` (how a skill and a persona are written).
- `docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md`.

## Files

The footprint of row 2 of the phase table. The three skill trees are generated: `npm run build:skills`, never by hand.

## Steps

1. `core/agents/observer.yaml`: rigor `standard` (D11), skill `fgos-observer`, tools Read, Write, Bash; `on_wake`: run the skill from its first
   step; a turn with nothing new ends at once. Its boundary: records only, never unblocks, never proposes a fix (D7).
2. `core/skills/fgos-observer/SKILL.md`, in this order:
   - **Every turn starts the same:** `fgos mailbox inbox --claim` (an unread wake blocks the next one, on every CLI); then look for a
     ledger with `state: open` under `.fgos/observe/private/observer/`. Found: go on in it, and write the gap if turns were missed. None: a new
     watch; write the header (what, until when, who asked) from the owner's words or mail, else "everything now running, 4 hours", and
     say which in one line.
   - **Check the clock once per watch:** `fgos scheduler jobs --json` lists `observer-clock`. If not, tell the owner on screen that nobody will wake
     you, with the row to add (`references/clock.md`).
   - **Look:** the read commands of `references/what-to-read.md`; compare with the last look; nothing new ends the turn.
   - **Write first (D8):** a problem goes into the ledger, with time, place and what was seen, before any further reading. Then find out more;
     then `fgos friction record`; when it is clear, write or extend its entry in the report draft (D10).
   - **Grave matters (D9, §3 point 18):** the first line of every turn on your own screen until the owner says they know. A CLI's own
     notification is an optional extra.
   - **End (§3 point 17):** the time is up, the watched work is over, 2 hours with nothing new, or the owner says stop. Then, in this order: finish the
     report, `fgos land --paths <report>`, open and link the backlog rows, set the ledger `closed`, raise `coordination-help` with the
     reason `observer finished: <report>; stop head:observer-watch`. A land that fails stops the order there: the session is not given up
     before the report is on main.
   - **Never:** type into or mail another session, ask anyone to fix something, change a row's status, propose a fix in the report,
     put a person's own words in a tracked file (code, path and line number only; the words stay in the ledger, §3 point 16).
3. `references/report-shape.md`: the five parts of §6, one shape per problem, checked and guessed kept apart, times not watched, tokens and
   wakes when known ("not measured" otherwise). `references/what-to-read.md`: `dispatch inspect --attention`, `questions`, `ticket list`, `session read`,
   the head records under `.fgos/runtime/session-rotation` (when `session list` answers `reply-too-large`), run records, `/proc/loadavg`,
   transcripts (Claude Code's only; other CLIs by screen and run records); blind spot: the host's `/tmp`. What one domain knows comes from
   the views its pack declares; name no domain. `references/clock.md`: the scheduler row, why its interval must stay above 10 minutes.
4. Supervisor skill. `answers-and-help.md`, a section "Observer" beside "Coach due": a help event whose reason starts `observer finished:` is
   answered by `fgos session stop observer --name watch --reason "report landed"` after checking that the report is on main; nothing else is done with the report.
   `plans-and-releases.md`: `session-gone` or `head-gone` for `head:observer-watch` with a ledger still `state: open` is answered by
   `fgos session start observer --name watch`; with none open, only mark it handled. Keep the sentences that
   `test/skills/fgos-supervisor-idle-lead.test.mjs` pins.
5. `core/skills/fgos-secretary/SKILL.md`, one row in the route table: the owner asks to watch something:
   `fgos session start observer --name watch`, then mail `head:observer-watch` what to watch and until when.
6. `docs/platform/supervision/spec.md`: who opens, reopens and stops the observer, and that its clock is a project's scheduler row.
   `docs/reading-map.md`: one line after the coach's. `changelog.d/261229-1144-on-demand-observer.md`: one `- Added:` line that also tells other
   projects which scheduler row to add.
7. `npm run build:skills`.

## Verification

`npm run build:skills` leaves no diff, `node --test test/skills/`, `fgos agents list --json` run with the worktree as `--dir` names
`observer`, `node scripts/check-decision-citation-drift.mjs`, criterion 8's grep, then `fgos coding test run --base <branch point>`.
A reviewer who did not write the skill reads it against criteria 4, 6 and 7 and against the row of phase 1: every verb the skill calls
is allowed to `observer`.

## Rollback

Revert the phase's commits; nothing outside the branch changed.
