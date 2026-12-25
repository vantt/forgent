---
contract: plan-v1
title: "Mailbox: the scheduled cross-machine sync runs again, a send to a session no longer running is refused at once, and status shows delay and loss per route"
status: draft
blockedBy: []
footprint:
  - plans/261225-1225-mailbox-delivery-latency-and-loss/**
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - apps/fgos/src/wiring/mailbox_remote.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/mailbox/rust/store/src/verbs.rs
  - packages/mailbox/rust/store/tests/verbs.rs
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/scheduler/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261225-1225-mailbox-delivery-latency-and-loss.md
base: 03e2da5b29e3df0a1325f35e9661f399074e3c10
source:
  - p-whvn2fgyep
created: 2026-12-25
---

# Mailbox delivery latency and loss

Mode: standard (bug fixes and a read-only report in existing code). `small` would not cover it: the send fix changes who can
be reached by role, which is existing tested behaviour.

## Numbers before any change

fg-server2, from the mailbox record (about 24 h) on 2026-12-25 12:34 (+07). p95 is what `status` reports. "Active" splits at
10:17:52, when the release holding `a49a274351` (a wake is typed at any CLI version) was activated, not when it was committed.

| Route | Sent | Mails | p50 / p95 / max | Not delivered |
|---|---|---|---|---|
| wake took effect | before active | 86 | 4 s / 70 min / 2.0 h | 4 waiting, 2 expired |
| wake took effect | after active | 35 | 3 s / 48 s / 55 s | 1 waiting |
| wake dropped by a quota | before / after | 10 / 3 | 31 s / 2.2 min / 2.2 min; 40 / 48 / 48 min | 0 |
| no wake asked | before / after | 17 / 3 | 7 min / 11.8 h / 11.8 h; 77 s / 18 / 18 min | 3 waiting |
| from another machine, counted after it arrived here | before | 11 | 10 min / 7.1 h / 7.1 h | 3 waiting |
| to another machine | all | 11 | no receipt came back for any | unknown |

Effective wakes were already fast from 2026-12-24 21:14, 13 h before the fix was active (29 mails, max 64 s), so the fix is
not shown to be what made them fast. The row's older numbers (p50 4.49 h, p95 18.75 h) are from **fg-server** and were not re-read.

## Causes

1. **Proven: the scheduled cross-machine sync does nothing.** The job row `mailbox-sync` starts `fgos hook mailbox-sync` with no
   flags (row from `f581ac3b4a`; `6574b7dbc7` removed the timer that passed them, 2026-12-21). `parse` in
   `apps/fgos/src/wiring/mailbox_sync.rs` accepts only `--dir <project> --remote <name>` and otherwise returns silently. It starts
   every 60 s and its log is 0 bytes. Mail between machines moves only when a hook or a send starts a child, and children inside a
   cage fail on the read-only Event Store (3,516 lines in `sync.log` since 2026-11-08). A receipt that cannot be written is
   retried later, not lost. That this explains the 11 missing receipts is likely, not proven: fg-server could not be read.
2. **Proven: mail to a session its process has left is accepted and then waits a day.** One Claude process can switch between
   sessions. `register_confined_heads` (`mailbox_verbs.rs`) registers whichever session an alias names, without checking that it is
   caged or still running, so the send answers `recorded`. It also takes the address from the session in use (one process, one
   binding) until that session's next hook. Seen on pid 26261: `951798b3` holds `lead:SUPERVISOR` but was not the session running;
   none of the 9 mails sent to it on 2026-12-24 was delivered. No mail to the displaced session was lost.
3. **Not proven: why mail without a wake waited up to 11.8 h.** An idle head should be nudged after 30 min here
   (`sessionIdleLimit` 2 times 900 s). The slowest mail went to `head:planner-p-ieeze5slnl`, alive with no running ticket. The keeper
   was running that night, but `nudge_idle_heads` (`supervision.rs`) throws away what each nudge came to, so the night cannot be
   reconstructed. A likely cause is that typed wakes were still refused for this Claude version until 10:17.

The Observe store holds no delivery record for the mailbox, SendMessage or typing into a pane, so the mailbox is measured
from its own record. Dropping SendMessage is an open owner question (`q-ta6d2k6hsn`).

## Outcome

The host syncs mail between machines every minute without any session's help. A sender whose recipient is no longer running
is told at once instead of a day later. `fgos mailbox status` shows delay and loss per route, and every idle nudge leaves
its result.

## Acceptance criteria

1. [core] The argv of the built-in `mailbox-sync` job, read from `core/config-standard/scheduler.yaml` and run in a project's
   main checkout, pushes an unsealed mailbox event to the remote (`apps/fgos/tests/mailbox_sync_child.rs`).
2. [core] A malformed `mailbox-sync` call ends with status 0 and says why on stderr; a second scheduled run while one still
   runs ends without doing work (same file).
3. [core] A send by alias to a session whose process now runs another session is refused with its own reason, before the
   other-machine route and the held-for-role route; nothing is recorded and the running session keeps its binding and
   generation (`apps/fgos/tests/mailbox_routes.rs`).
4. [core] A caged head stays reachable by role with no binding, and after `/clear` when the record still holds its old session (same file).
5. [core] `fgos mailbox status --json` gives count, p50, p95, max, waiting and expired for `woken`, `wakeDropped`, `notWoken` and
   `inbound`; waiting mail nobody can receive, apart from role mail that waits for a holder; and the delay from send to receipt for
   mail to other machines. Existing fields are unchanged (`packages/mailbox/rust/store/tests/verbs.rs`, `mailbox_routes.rs`).
6. [core] Each idle nudge records its result for the head it was for (`apps/fgos/tests/supervision_verbs.rs`).
7. [debt-ok] The cause of the missed idle nudge is reproduced by a failing test and fixed.
8. [core] The closing gate shows no new red (`fgos release check --worktree <path>`).
9. [core][live-proof: supervisor] On the activated release, 24 h of numbers from both machines are reported to the owner beside
   the table above, with the cross-machine receipts and the nudge results.

## Non-goals

- Changing the wake quota, the default of `--wake`, the record TTL or the idle limit.
- Offering an old session's mail to a new session of the same process (settled in the mailbox spec, section 5.1).
- The direct link between machines (`261224-2212-message-bus-level-one`). That plan falls back to this sync, so the fix is needed either way.
- Measuring SendMessage or pane typing, or adding a delivery record to Observe.

## Approach

- **Sync.** With no arguments the child takes the project from its working directory (the scheduler starts jobs in the project
  root) and the remote from `CrossMachine`, and holds the job's own lock as `presence measure` does. Rejected: flags in the job
  row, which every project shares and which cannot name a directory or a remote.
- **Send.** Ask which session the recipient's process runs now (`read_claude_session`, already used in `mailbox_identity.rs`). Refuse
  only on a positive answer that it is another session; when that cannot be read, behave as today. Rejected: skipping
  registration whenever the process is bound under another key, because that also refuses a caged head after `/clear`.
- **Status.** Extend the existing signals; no new verb, store, config key or Observe kind.
- **Idle nudge.** Keep the result `renudge` already returns, then try to reproduce the miss.

| Risk | Level | What proves it |
|---|---|---|
| A caged head becomes unreachable by role | medium | criterion 4, and the existing confined-head test unedited |
| A refused role mail still leaves by another route | medium | criterion 3 covers both routes |
| Two syncs overlap once the job does real work | low | criterion 2 |
| Conflict with `261224-2212-message-bus-level-one` (same mailbox files) | medium | met at land |

`impact-analysis: full` (the reality check queried it: `in-process`, not stale). Each phase runs it on the symbols it changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The no-argument form of the sync child | agent-mailbox | inside `mailbox_sync.rs`; no new file |
| The refusal for a recipient no longer running | agent-mailbox | inside `mailbox_verbs.rs` and `mailbox_identity.rs`; no new file |
| Delay and loss per route in status | agent-mailbox | inside the store's `signals` and `mailbox_remote.rs`; no new file |
| The kept result of an idle nudge | supervision | inside `nudge_idle_heads`; no new file |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The scheduled sync runs](phase-01-scheduled-sync.md) | - | apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/tests/mailbox_sync_child.rs, docs/platform/scheduler/spec.md | 1 | draft |
| 2 | [Refuse a recipient no longer running](phase-02-refuse-session-not-running.md) | - | apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/mailbox_identity.rs, apps/fgos/tests/mailbox_routes.rs | 1 | draft |
| 3 | [Status shows delay and loss per route](phase-03-status-per-route.md) | 2 | packages/mailbox/rust/store/src/verbs.rs, packages/mailbox/rust/store/tests/verbs.rs, apps/fgos/src/wiring/mailbox_remote.rs, apps/fgos/tests/mailbox_routes.rs | 2 | draft |
| 4 | [Idle nudges leave their result](phase-04-idle-nudge-result.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md | 1 | draft |
| 5 | [Spec, changelog, closing gate](phase-05-integration.md) | 1, 2, 3, 4 | docs/platform/agent-mailbox/spec.md, changelog.d/261225-1225-mailbox-delivery-latency-and-loss.md, plans/261225-1225-mailbox-delivery-latency-and-loss/reports | 3 | draft |

Estimate: about 200 lines of source, 350 of tests, one to two days.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land mailbox-delivery-latency-and-loss/plan | lead |
| read the live numbers after the release, on each machine | fgos mailbox status --json | supervisor |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row asks for Observe evidence per delivery means. Observe has none, so only the mailbox is measured, from its own record; SendMessage and pane typing stay unmeasured | pending |
| The row asks that the causes are proven. The cause of the 11.8 h wait may stay unproven and be closed as named debt (criterion 7) | pending |
| Mail to the role of a session that is no longer running is refused at once, where today it answers `recorded` | pending |

### Split
One land: small independent fixes that need no compatibility step between them, undone by one revert.

## Owner questions

The approval question is asked next; its id goes here once answered.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and was given only the plan and the procedure. It read the first draft; the revision below was not read again.
Worst case: while the process holding `lead:SUPERVISOR` runs another session, every mail to that role is refused; on the last 24 h that is all 8 mails sent to that session still in the record, none of which was delivered today either.
Not checked: fg-server (its numbers, whether its sync has the same defect, why no receipt came back); whether another machine holds `lead:SUPERVISOR`; test runs.

| finding | disposition |
|---|---|
| The before/after split used the commit time; the fix was active only from 10:17:52 | accepted: verified on both releases, table redone, the claim that the fix cured the delay withdrawn |
| The plan narrows the row's done-when without saying so | accepted: listed under Beyond the rule for the owner |
| `remote` counted only inbound mail from its arrival, so it could not show the sync fix working | accepted: renamed `inbound`; send-to-receipt delay added for outbound mail |
| A refused role mail could still go to another machine or be held on an ended head | accepted: criterion 3 refuses before both routes |
| The send rule could not tell which session is current and would refuse a caged head after `/clear` | accepted: the rule reads the running session; criterion 4 added |
| No mail to a displaced session was lost, so the title overstated the fix | accepted: title, cause 2 and outcome reworded |
| `stranded` counted role mail that can still be delivered | accepted: role mail is counted apart |
| The idle limit is 30 min, and the keeper did run that night | accepted: cause 3 corrected, phase 4 added |
| Status routes did not match the baseline table | accepted: four routes and p95 in both |
| A slow sync can overlap the next one | accepted: the job holds its lock, criterion 2 |
| `sync.log` covers weeks, not a day; the mail total did not add up; impact analysis was not queried | accepted: corrected |
| The unit test on empty arguments is not in the phase command | accepted: added to phase 1 |

## Risks and rollback

Revert the plan's merge commit. No stored format, config key or event changes, so nothing needs migrating back. Undoing it
returns to a sync that does nothing and to strandings that show only after 24 h.
