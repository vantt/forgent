---
contract: plan-v1
title: "Mailbox: the scheduled cross-machine sync runs again, a send never strands another session's mail, and status shows delay per route"
status: draft
blockedBy: []
footprint:
  - plans/261225-1225-mailbox-delivery-latency-and-loss/**
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - apps/fgos/tests/mailbox_routes.rs
  - packages/mailbox/rust/store/src/verbs.rs
  - packages/mailbox/rust/store/tests/verbs.rs
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/scheduler/spec.md
  - changelog.d/261225-1225-mailbox-delivery-latency-and-loss.md
base: 03e2da5b29e3df0a1325f35e9661f399074e3c10
source:
  - p-whvn2fgyep
created: 2026-12-25
---

# Mailbox delivery latency and loss

Mode: standard (two bug fixes and one read-only report in existing code, over two components). `small` would not cover it:
the send fix changes who holds an address, which is existing tested behaviour.

## Numbers before any change

Read on fg-server2 from the mailbox record (about 24 h of mail, 161 mails) on 2026-12-25 12:20 (+07). Route is what the
sender asked for and got. "Fix" is `a49a274351` (2026-12-24 21:14, a wake is typed at any CLI version).

| Route | Mails | Delay p50 / p90 / max | Not delivered |
|---|---|---|---|
| wake took effect, sent before the fix | 62 | 6 s / 38 min / 2.0 h | 7 pending, 1 expired |
| wake took effect, sent after the fix | 62 | 2 s / 47 s / 64 s | 0 |
| wake asked but dropped by a quota, after the fix | 13 | 38 s / 40 min / 48 min | 0 |
| no wake asked, sent before the fix | 13 | 61 min / 2.1 h / 2.1 h | 3 pending |
| no wake asked, sent after the fix | 14 | about 5 min / 7.1 h / 11.8 h | 2 pending |
| to another machine | 11 | no receipt came back for any | 11 unanswered |

The row's older numbers (p50 4.49 h, p95 18.75 h, 71 offers) are from **fg-server**, not this machine. They were not re-read.

## Causes

1. **Proven: the scheduled cross-machine sync does nothing.** `core/config-standard/scheduler.yaml` starts
   `fgos hook mailbox-sync` with no flags. `parse` in `apps/fgos/src/wiring/mailbox_sync.rs` accepts only
   `--dir <project> --remote <name>` and otherwise returns with status 0 and no text. The timer it replaced passed both flags;
   `6574b7dbc7` (2026-12-21) dropped them, and nothing in that plan says it was meant. The job is on here, starts every 60 s,
   and its log is 0 bytes. Mail between machines therefore moves only when a session's hook or a send starts a child, and
   children started inside a cage fail: about 3,500 of the 4,494 lines in `.fgos/runtime/mailbox/sync.log` are
   "Read-only file system" on the Event Store locks. A receipt that cannot be written is kept and retried, not lost
   (`settle` in `mailbox_ingest.rs`).
2. **Proven in code, matches the record: a send can evict a live session.** `register_confined_heads`
   (`mailbox_verbs.rs`) registers the session an alias names, so a caged head can be reached. `confined_head_of` never checks
   that the session is caged. When one Claude process has switched from session A to B, a mail to A's role registers A
   again, and `register` in the core removes B's binding (one process, one binding). B's next hook takes it back at a new
   generation, and mail for the older generation is never offered to A by address. Seen: pid 26261 alternates between `951798b3` (holds
   `lead:SUPERVISOR`) and `056cf296`, now at generation 10; generation 10 was made in the same second a mail to
   `lead:SUPERVISOR` was recorded (12:24:10). All 9 mails to `951798b3` from 2026-12-24 were undelivered: 2 expired, 7 waiting.
3. **Already fixed:** wakes refused because the Claude version was not in the tested list (`a49a274351`).
4. **Not proven: why mail sent without a wake waited up to 11.8 h.** The keeper should nudge an idle head after 1 h
   (`nudge_idle_heads`). Its run records start only on 2026-12-25 about 10:00, so whether it ran that night is unknown.
   The shared rule already tells heads to send with `--wake` (`core/skills/_shared/head-mail.md`). Phase 3 makes the route
   visible; phase 4 looks at it again with data.

The Observe store holds no delivery record for any of the three means (mailbox, SendMessage, typing into a pane): a scan of
the last 10 days found mail only in keeper, wake, land and friction records. So this plan measures the mailbox from its own
record, per route. SendMessage and pane typing stay unmeasured; dropping SendMessage is an open owner question (`q-ta6d2k6hsn`).

## Outcome

Mail to another machine is synced every minute by the host without any session's help. Sending a mail never takes the
address away from a session that is in use; a sender whose recipient cannot be reached is told at once instead of a day later.
`fgos mailbox status` shows delay per route and how many mails are stranded.

## Acceptance criteria

1. [core] The argv of the built-in `mailbox-sync` job, read from `core/config-standard/scheduler.yaml` and run in a project's
   main checkout, pushes an unsealed mailbox event to the remote (`apps/fgos/tests/mailbox_sync_child.rs`).
2. [core] A malformed `mailbox-sync` call still ends with status 0 but says why on stderr (same file).
3. [core] When a process holds a binding for session B, a send to the role of session A of that process leaves B's binding
   and generation unchanged, records nothing, and is refused; a caged head with no binding is still registered and
   reached (`apps/fgos/tests/mailbox_routes.rs`).
4. [core] `fgos mailbox status --json` gives `n`, `p50`, `p95`, `max` for each of `woken`, `notWoken` and `remote`, and a
   `stranded` count, with every existing field unchanged (`packages/mailbox/rust/store/tests/verbs.rs`).
5. [core] The closing gate shows no new red (`fgos release check --worktree <path>`).
6. [core][live-proof: supervisor] On the activated release, 24 h of numbers from both machines are reported to the owner beside
   the table above, with `stranded` and the cross-machine receipts, and a verdict on cause 4.

## Non-goals

- Changing the wake quota, the default of `--wake`, the record TTL or the idle limit.
- Offering an old session's mail to a new session of the same process (settled in the mailbox spec, section 5.1).
- The direct link between machines (`261224-2212-message-bus-level-one`). That plan falls back to this sync, so the fix is needed either way.
- Measuring SendMessage or pane typing.

## Approach

- **Sync.** With no arguments the child takes the project from its working directory (the scheduler starts every job in the
  project root) and the remote from `CrossMachine`, the same config the hook reads. Rejected: flags in the job row, because
  that row is shared by every project and cannot name a directory or a remote; placeholders in the job table, a new mechanism for one row.
- **Send.** Registering on behalf of a *recipient* is skipped when the record already binds that process under another
  key. Registering the *caller* is unchanged: the caller is the session in use. Rejected: letting old mail follow a returning
  session, which changes a settled generation rule and hides the eviction instead of stopping it.
- **Status.** Extend `signals`; no new verb, store, config key or Observe kind.

| Risk | Level | What proves it |
|---|---|---|
| A caged head becomes unreachable by role | medium | the existing `a_confined_head_the_hook_could_not_register_...` test stays green, unedited |
| Host sync every 60 s collides with a hook's child | low | the sync already gives up when another holds the seal lock; two-machine tests in `mailbox_routes.rs` |
| A sender that used to get `recorded` now gets a refusal | medium | criterion 3; `answers-and-help.md` already says what to do on a refused `lead:SUPERVISOR` send |
| Merge conflict with the message-bus plan | medium | small edits, landed first where possible; conflicts are met at land |

Impact analysis was not queried while planning (`impact-analysis: degraded`); callers were found with `rg`. Each phase runs it before editing.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The no-argument form of the sync child | agent-mailbox | inside `mailbox_sync.rs`; no new file |
| The rule that a send does not evict a live binding | agent-mailbox | inside `mailbox_identity.rs`; no new file |
| Delay per route and stranded count in status | agent-mailbox | inside the store's `signals`; no new file |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The scheduled sync runs](phase-01-scheduled-sync.md) | - | apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/tests/mailbox_sync_child.rs, docs/platform/scheduler/spec.md | 1 | draft |
| 2 | [A send never evicts a live session](phase-02-send-keeps-live-binding.md) | - | apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/mailbox_identity.rs, apps/fgos/tests/mailbox_routes.rs | 1 | draft |
| 3 | [Status shows delay per route](phase-03-status-per-route.md) | - | packages/mailbox/rust/store/src/verbs.rs, packages/mailbox/rust/store/tests/verbs.rs | 1 | draft |
| 4 | [Spec, changelog, closing gate](phase-04-integration.md) | 1, 2, 3 | docs/platform/agent-mailbox/spec.md, changelog.d/261225-1225-mailbox-delivery-latency-and-loss.md, plans/261225-1225-mailbox-delivery-latency-and-loss/reports | 2 | draft |

Estimate: about 90 lines of source, 170 of tests, under one day.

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
None.

### Split
One land: three small independent fixes that need no compatibility step between them, undone by one revert.

## Owner questions

None yet; the approval question is asked after the reality check.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

Revert the plan's merge commit. No stored format, config key or event changes, so nothing needs migrating back. Undoing it
returns to a sync that does nothing and to strandings that show only after 24 h.
