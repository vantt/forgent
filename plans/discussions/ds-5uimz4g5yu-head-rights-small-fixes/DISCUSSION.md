---
discussion: open
id: ds-5uimz4g5yu
domain: coding
source: plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md (wave 1, item 6 "Cheap rights fixes")
rows: p-kihregmfxm, p-ti6npmvown, p-7yffe3obap
---

# Head rights: small fixes

## 1. Trạng thái hiện tại

Round 1 (2026-11-28 19:58 +07, shaper head `head-rights-small-fixes`). No owner question was pending for this
discussion, so it starts from the portfolio. The topic comes from the secretary's priority order of 2026-11-28 16:30, wave 1
item 6, "Cheap rights fixes". It covers three backlog rows. Scouting is done for all three (§3, evidence column).

- **Lean, not settled:** p-kihregmfxm is a one-rule widening of the existing cancel door (§3 R1). p-ti6npmvown may already
  be half solved: the mail door from inside the cage has landed, and `lead:SUPERVISOR` now has a mailbox row (§3 R3).
  p-7yffe3obap is a diagnosis, not a rights fix (§3 R5).
- **Open:** whether p-7yffe3obap stays here or moves next to its likely cause p-dgs2lsfudr in the stop/wake discussion
  `ds-aozqmqwk5h` (§3 R5). No owner question has been asked yet. Each lean is inside the approved frame, so the shaper
  decides it and reports it.

## 2. Mục tiêu & đề bài

The owner's order (via the secretary, 2026-11-28) is that Miu and the supervisor get the rights and stability to run
the release by themselves. This discussion holds the three cheap pieces of that order. Each one makes a head unable to
finish a job it owns, so the job turns into an owner question.

1. The supervisor and the secretary cannot close an owner question that is moot or settled elsewhere when the head that
   asked it has ended (`not-asker`). The owner keeps seeing such questions as waiting on them.
2. The confined supervisor cannot hand work its cage refuses to the unconfined `lead:SUPERVISOR` session. Every such job
   becomes an owner question asking the owner to paste it by hand.
3. Miu acts far less than the supervisor, although by design both hold the same powers.

The outcome is one small plan. It closes 1 and 2 through the doors that already exist (no new verb and no new mechanism;
RUL104, L10), and it either proves the cause of 3 or hands 3 to the discussion that owns that cause.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| R1 | p-kihregmfxm: who may close a question they did not ask | **lean: widen `may_close`** | `packages/questions/rust/src/usecase.rs:85-97` `may_close`: allows the asker session, a session holding the same `head:` role, or any head for a migrated question or one whose asker had no `head:` role. Both `ack` (:393) and `cancel` (:422) use it. `cancel` already needs `--reason` and records `by` and `reason` (:413-433), and it never writes an owner answer, which is what the row's "Done when" asks for. Lean: add one clause, "the caller holds the `supervisor` or `secretary` head role", for **cancel only**. Ack stays the asker's, because only the asker acts on an answer. This is a one-line rule change on the existing door, with no new verb. The row's notes call the door shape "a mechanism choice for the owner". With one door already doing every other part of the job, RUL104 picks the widening, so the shaper decides it. |
| R2 | p-kihregmfxm: a question whose `ref` plan is `done` is "closed or flagged without the asker" | **lean: supervisor skill step, no new code** | Automatic closing would be a new mechanism. The supervisor already drains on every wake (497 `supervisor-2611*` reports in `plans/reports/`). Lean: the supervisor skill gains one drain step. It lists the open questions whose `ref` plan is `done` and cancels them with a reason that names the plan. Mark this criterion `debt-ok`. |
| R3 | p-ti6npmvown: the supervisor cannot reach `lead:SUPERVISOR` | **partly moot, to verify** | The row (2026-11-26) records `mailbox send` refused `unknown-name` and no mailbox row. Since then plan `261125-2313-head-communication-agent-to-agent` (mail from inside the cage through the request socket) is `done`. Today (2026-11-28 19:57) `fgos identity resolve lead:SUPERVISOR` answers handle `claude-f6jt@fg-server2` with liveness `unknown`, and `fgos mailbox list` now has the row `forgent-claude-40 claude-f6jt@fg-server2`. The skill route `core/skills/fgos-supervisor/SKILL.md:164-168` still says "send one SendMessage", a tool a confined head does not reach across sessions. Lean: the skill names `fgos mailbox send --to lead:SUPERVISOR` as the one door. Done is proved by one live send from a confined supervisor head that the session receives. When none is live, the owner question stays the fallback the skill already names. |
| R4 | p-ti6npmvown vs the retirement of `lead:SUPERVISOR` | clear | `docs/platform/supervision/spec.md:276`: the manual `lead:SUPERVISOR` session retires once the supervisor head runs one plan end to end alone. This fix serves only until then. It adds nothing that outlives that session: no new door, only the skill line. |
| R5 | p-7yffe3obap: Miu acts far less than the supervisor | **open: here or ds-aozqmqwk5h** | It is a diagnosis ("cause proven from evidence"), not a grant change. A rough measure: `plans/reports/` holds 497 `supervisor-2611*` and 12 `secretary-2611*` reports. The row names p-dgs2lsfudr (the secretary's 15-minute tick stops for hours) as a likely cause. That row is in the stop/wake discussion `ds-aozqmqwk5h` (owner question `q-swo2q2gvol` concerns its secretary-wake part). Lean: keep only the evidence-gathering task here (wakes, ticks and acts of both heads over one window, read-only). If the cause is the tick, hand the fix to ds-aozqmqwk5h. If the cause is the charter or the skill, fix it here. |
| R6 | Authority owner of the "who may close" rule | clear | `fgos authority locate "who may close an owner question it did not ask"` gives a weak best match, `session-host/head-permissions.v1` (score 3). The rule actually lives in the questions crate (`may_close`). It is not a new component or decision kind, so no `declare` is needed. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
|---|---|---|---|
| _(none yet; leans in §3 R1-R3 become D-IDs once they hold a second round)_ | | | |

## 5. Q&A log

- 2026-11-28 19:58 +07 — Shaper opened the discussion from the secretary's priority report (wave 1 item 6). Scouted the
  three rows, the `may_close` rule, the supervisor skill's lead:SUPERVISOR route, the mailbox list and the report
  counts. Recorded the leans R1-R5. No owner question asked.

## 6. Thiết kế đã chốt {#design}

_Draft from the leans; it becomes settled once §4 holds D-IDs._

- **Close a moot question.** `may_close` splits in two. Ack keeps today's rule. Cancel also admits a caller holding the
  `supervisor` or `secretary` head role. The cancel record already carries `by` and `reason`, and no owner answer is
  ever written. The supervisor's wake drain cancels open questions whose `ref` plan is `done`.
- **Reach lead:SUPERVISOR.** The supervisor skill's refused-work route says `fgos mailbox send --to lead:SUPERVISOR`,
  proved by one live send. The owner question stays the fallback when the session is not live.
- **Miu's low activity.** First prove the cause from evidence. Then route the fix to the owner of that cause.

## 7. Danh mục hạng mục / task {#tasks}

### Close a moot question {#task-cancel-moot}
- Goal: p-kihregmfxm. §6 first bullet. Draft verify: `cargo test -p fgos-questions` with one owning test (a supervisor
  session cancels a question whose asker session has ended, and the record names the supervisor and the reason, with no
  answer event). One wiring proof only if the head route needs one.

### Supervisor reaches lead:SUPERVISOR by mail {#task-reach-lead-supervisor}
- Goal: p-ti6npmvown. §6 second bullet. Draft verify: a live send from a confined supervisor head to `lead:SUPERVISOR`
  that the session receives, plus the skill line.

### Prove why Miu acts less {#task-miu-activity}
- Goal: p-7yffe3obap. Read-only evidence over one window, then a fix here or a hand-off to ds-aozqmqwk5h (§3 R5).
