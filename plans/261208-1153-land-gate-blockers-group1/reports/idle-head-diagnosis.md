# Idle head with queued mail or an open event is never re-woken: diagnosis

Phase 6, row `p-uknpx5rgp5`, acceptance criterion 10. Read-only; from source and stored evidence, 2026-12-08. Nothing
was built or run beyond read-only reads. Evidence is `path:function` or a quoted output.

## 1. What exists today

- **The idle event.** `core/watcher/definitions/session-idle.query.json` counts `fgos.session.activity` rows per
  `subject.id` in the lookback window and raises a row when the count is `gt` `watcher.sessionIdleLimit`; the row's
  `ts` is `max:ts`, the session's newest activity. `packages/supervision/rust/src/watcher.rs:event_id` hashes
  `kind|subject|ts`, and `queue.rs` never raises an id twice, even after it is handled. So the event is made by
  activity, and a new one needs a new activity instant. Silence produces nothing (spec 6.1 states the same;
  `p-4uqiyjwrtd` fixed only that the watcher is armed and wakes: `.fgos/config.yaml` now has `sessionIdleLimit: 5` and
  `actions.session-idle: wake-supervisor`, commit 3d97af23cd).
- **The mail nudge.** Sent at `send` time only: `packages/mailbox/rust/store/src/verbs.rs:nudge_target` (called from
  `nudge_report`), bounded in-process retries (3 tries, about 10 s) inside that one `send`. Channels per CLI version:
  `adapters.v1.json` (`codex queue` push, `typedNudges`, claude socket), typed channel through
  `apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs` and `packages/session-host/rust/src/pane_io.rs:typed_wake`.
- **The "one outstanding nudge" rule.** `packages/mailbox/rust/core/src/delivery.rs:wake_outstanding` is true while any
  earlier message to the same address and generation has `effective_wake` and state `Recorded` or `InFlight`
  (`policy.rs:pending`). `nudge_target` then returns `NudgeReport::Pending` without calling any channel.
- **`session type`.** `apps/fgos/src/wiring/supervision.rs:type_into_session` (about line 4290) refuses
  `target-not-stuck` unless an unhandled event's subject matches the session (`names_session`: id, CLI id, handle, role,
  slot key). The supervisor (an LLM) uses it only after it is woken.
- **The keeper.** `tend_heads` (supervision.rs:1879) does sleep, release rotation and login refresh. It never wakes an
  idle head with mail or an open event. Its wake is itself a mail (`keeper::delivery`), so it is subject to the same
  outstanding rule.

## 2. Live reproduction: not possible now (marked unproven)

`fgos mailbox status --json` on the main checkout at 2026-12-08T08:37Z: `queue.pending: 0`, `oldestAgeMs: null`,
`undrained: []`, 9 heads, `hookLockBusy.count: 1`. No head has queued mail right now, so there is no idle head with
mail to inspect, and I cannot state how long any head stayed idle or whether a nudge was refused. `fgos session list`
timed out (`identity-unavailable ... ETIMEDOUT`). The 2026-12-07 incident ("two idle leads sat an hour each") is
recorded only as a config note (`.fgos/config.yaml` `@fgos:why` on `session-idle`); its per-lead snapshot was not
retained (spec 6.1 says the same of 2026-11-22). The proof of the causes below is therefore by source, not by a
captured episode; phase 14's live proof (`idle-lead-live-proof.md`) is what closes it.

## 3. Causes, each with its evidence

The phase's four candidates, checked:

**C1. Threshold counts activity, not silence: PROVEN (source).** The having clause is `count(rows) > limit`. With the
standard limit 0 it fires for any session with one activity row; with the project's 5 it fires for any session with
more than 5 rows in the 24 h lookback (`watcher.lookbackSec` 86400), that is for a busy head. The row's `ts` is the last
activity, so an idle head's id never changes and the one existing event is deduplicated. The `@fgos:why` in
`.fgos/config.yaml` ("five idle periods so a head between two tool calls does not wake the supervisor, but a lead idle
for an hour does") describes a semantics the definition does not have: the key's own doc says "Consecutive idle
periods" but nothing counts periods. Corroboration: `plans/261122-0118-heads-stable-and-able/reports/baseline-wake-and-idle.md`
(688 of 688 `session-idle` rows were false alarms, 94.9% of those sessions active within 15 minutes). The fixture
`packages/supervision/rust/tests/fixtures/definitions/session-idle/expected.json` only shows the row appearing at limit
0. Consequence: the head that is idle with mail produces no event until it does something; after it was once alarmed
and handled, never again. This is the main cause of "not re-woken".

**C2. A nudge that never reached the pane blocks every later nudge: PROVEN (source), live frequency unproven.**
`wake_outstanding` depends on the message still being `Recorded`, not on a nudge having been delivered. If
`typed_wake` refuses (`busy`, `composer-not-empty`, `dialog-open`, `unknown`, `untested-cli-version`, `no-pane`) or
`nudge_target` returns `Refused("version-unreadable" | "version-not-tested")`, the message stays `Recorded`, the
`send` reports a refusal, and no code path ever tries again: the next `send --wake` to that address returns `Pending`
without a channel call, and nothing else retries. The only thing that clears it is the head draining at a hook, which
an idle head does not do. The retry is 3 tries within about 10 s of the send, so a head that is busy or has a draft in
its composer for longer is never woken. Not proven: how often this happened on the real machine (no captured report).

**C3. No open event names the session, so `session type` refuses: HOLDS as a gate, but is not the cause of the missed
wake.** `type_into_session` is by design a stuck-session tool, and an event whose subject is the CLI session id passes
`names_session`. The gap is that when mail is queued for an idle head and no event exists (C1), the supervisor has no
grant to type, and no other actor has a reason to. This is a consequence of C1, not an independent fault. I propose no
change to the gate; phase 14's "the event is the grant" is met by making C1's event exist.

**C4. Typed wake refused for the CLI version: NOT PROVEN, not the main cause.** The accepted versions are data
(`adapters.v1.json` `typedNudges`: codex 0.163.0, agy 1.4.2; claude and the other tested versions use the socket or
`codex queue`; pi and omp have no channel and report `turn`). A head on an untested version is refused by design and
reports it. I did not read any real head's CLI version. This is a coverage limit, not a defect in the re-wake logic.

**C5. Unarmed and unit-less: PARTLY.** The standard default `watcher.sessionIdleLimit: 0` plus `watcher.enabled: false`
means a fresh project raises nothing; this checkout arms both in `.fgos/config.yaml`. "Unit-less" is confirmed: the
doc says periods but the definition counts rows (C1).

Conclusion: the proven cause is C1 and C2 together. The detection is keyed to activity, so silence never raises it
again; and the mail path never retries a nudge that was not delivered, while its outstanding flag stays true.

## 4. Smallest corrections and the files they need

1. **C1: make elapsed silence decide idle.** Change `core/watcher/definitions/session-idle.query.json` so the row is
   raised when `now - max:ts` is at least `limit` periods (the period is the watcher's `activeIntervalSec`), not when
   the row count passes it; and, because the id is `kind|subject|ts`, add one new id per silence episode
   (`ts` = the instant the silence crossed the limit, or `max:ts` plus the bucket), so a handled alarm can recur after
   new activity and a new silence. Whether the query language can express `now - max:ts` is not proven: I did not read
   `packages/supervision/rust/src/definitions*` for it. If it cannot, the smallest door is the row builder in
   `packages/supervision/rust/src/watcher.rs` (a Rust definition source, like the `review-due` and `main-notes-outrun-code`
   ones) rather than a query file. Raise the standard default from 0 to a value that arms it (the project already uses
   5): `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`,
   `packages/config/contracts/fixtures/registry-defaults.v1.json`, and fix the key's doc line to say what is measured.
   Proof: `packages/supervision/rust/tests/watcher.rs` (the existing session-idle case at line 412 is where the new
   behaviour is pinned) and `packages/supervision/rust/tests/definitions.rs` with its fixture dir.
2. **C2: retry a refused or undelivered nudge once, then raise.** The re-nudge needs the mailbox door:
   `packages/mailbox/rust/core/src/delivery.rs` (`wake_outstanding` must also know whether the nudge was delivered and
   when it was tried; the snapshot already keeps bounded nudge outcome counters, `mailbox.counters.maxKeys`) and
   `packages/mailbox/rust/store/src/verbs.rs` (`nudge_target`, add a retry entry that the watcher can call for an
   address whose oldest wake message has been pending longer than the idle limit). The watcher side is
   `apps/fgos/src/wiring/supervision.rs` (a step in or beside `tend_heads` that, for each live head the host reports
   `Idle` with a pending wake message or an unhandled event naming it, calls that mailbox door; `Busy` and `Unknown` are
   left; a nudge that is outstanding past the limit is retried once and then raised through `raise_tending_failure`'s
   door as one event). It must call the mailbox's nudge, never type text itself.
3. **C3, C4: no code change.** Document them in the phase 15 specs only if phase 14 changes the nudge contract.

### Footprint phase 14 needs

Inside phase 14's listed footprint: `packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`,
`apps/fgos/src/wiring/supervision.rs`, `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`,
`core/watcher/definitions/**`, `packages/config/contracts/fixtures/registry-defaults.v1.json`, the live-proof report and
the changelog fragment.

Outside it, to be widened with `fgos supervisor widen plans/261208-1153-land-gate-blockers-group1 --phase 14 --path <p> --criterion 10`:

- `packages/mailbox/rust/core/src/delivery.rs` (outstanding rule for C2)
- `packages/mailbox/rust/store/src/verbs.rs` (retry entry for C2)
- the mailbox's owning test for the nudge: `packages/mailbox/rust/store/tests/nudge.rs` (existing proof; extend, add none)
- `packages/supervision/rust/tests/definitions.rs` and `packages/supervision/rust/tests/fixtures/definitions/session-idle/`
  if the query file stays the door (C1)
- `apps/fgos/tests/supervision_verbs.rs` only if the wiring step needs its wiring proof there

Phase 14 and phase 8 both edit `apps/fgos/src/wiring/supervision.rs`; keep the order phase 8 then 14.

## 5. Not proven

- Whether the definition query language can express elapsed time (decides query file vs Rust source for C1).
- How many real heads were left with a `Recorded` wake message after a refused nudge, and for how long (no captured
  episode; mail queue is empty now).
- The CLI versions of the heads that sat idle on 2026-12-07 (C4).
- Whether any other mail-sending path (the keeper's `keeper::delivery` wake) records its refusal anywhere the retry
  could read; the snapshot's counters are bounded and keyed by reason, not by address and time.
