---
id: ds-5uimz4g5yu
title: "Small rights fixes for the secretary and supervisor heads"
status: settled
source:
  - p-kihregmfxm
  - p-7yffe3obap
  - p-ti6npmvown
created: 2026-11-28
---

Origin: `plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md`, wave 1 item 6 ("Cheap rights fixes").

# Head rights: small fixes

## Hand-off {#handoff}

discussion: settled

- **Outcome:** the supervisor and the secretary close moot owner questions themselves. The confined supervisor hands
  work its cage refuses to `lead:SUPERVISOR` by mail. The cause of Miu's low activity is proven, then fixed here or
  handed to its owner. Fewer owner questions come from a head being unable to finish a job it owns.
- **Constraints:** grow existing doors only, with no new verb and no new mechanism (RUL104, L10). The cancel record
  never writes an owner answer. One owning proof per behaviour (design principle 8).
- **Non-goals:** a question that closes itself, or any automatic sweep in code (HR-D2). Changing who may ack.
  Retiring `lead:SUPERVISOR` (that is `docs/platform/supervision/spec.md:276`'s own condition). Fixing the secretary
  tick itself (`p-dgs2lsfudr`, in `ds-aozqmqwk5h`).
- **Acceptance criteria** (the shaper proposed the marks; the owner may change them):
  1. `[core]` `fgos questions cancel <id> --reason <r>` succeeds for a session holding the `supervisor` or `secretary`
     head role on a question it did not ask, including one whose asker session has ended. The cancelled record names
     that caller and the reason, and no `questions.answered` event is written. One owning test in the questions crate.
  2. `[core]` `fgos questions ack` keeps today's rule, so a supervisor or secretary that did not ask is still refused
     `not-asker`. This is covered by extending the same owning test, not by a new one.
  3. `[debt-ok]` The supervisor skill's wake drain lists open questions whose `ref` plan is `done` and cancels each with a
     reason naming the plan.
  4. `[core]` `core/skills/fgos-supervisor/SKILL.md` names `fgos mailbox send --to lead:SUPERVISOR` as the route for
     refused work, in place of SendMessage, with the owner question as the fallback when the session is not live.
     Proven by one live send from a confined supervisor head that `lead:SUPERVISOR` receives.
  5. `[core]` A read-only evidence note compares the secretary's and the supervisor's wakes, ticks and acts over one
     window and names the cause of Miu's low activity. A cause in the tick or wake goes to `ds-aozqmqwk5h` as a
     hand-off. A cause in the charter or the skill is fixed in this plan.
- **Open points that block only part:** whether criterion 4's live send succeeds. If the request socket mail does not
  reach `lead:SUPERVISOR`, criterion 4 falls back to "the skill names the owner question as the only route and stops
  trying the others" (the row's own alternative).
- **Source ids:** backlog `p-kihregmfxm`, `p-ti6npmvown`, `p-7yffe3obap`. Decisions HR-D1 to HR-D4.

## 1. Trạng thái hiện tại

Round 2 (2026-11-28 20:05 +07). The owner said yes to letting the supervisor and the secretary cancel owner questions
they did not ask (HR-D1). The leans from round 1 held without revision, so they were minted HR-D2 to HR-D4. The
discussion is settled and handed to a planner. No owner question is open.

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
| R1 | p-kihregmfxm: who may close a question they did not ask | **settled HR-D1** | `packages/questions/rust/src/usecase.rs:85-97` `may_close` allows the asker session, a session holding the same `head:` role, or any head for a migrated question or one whose asker had no `head:` role. Both `ack` (:393) and `cancel` (:422) use it. `cancel` already needs `--reason` and records `by` and `reason` (:413-433). It never writes an owner answer. |
| R2 | p-kihregmfxm: a question whose `ref` plan is `done` | **settled HR-D2** | The supervisor already drains on every wake (497 `supervisor-2611*` reports in `plans/reports/`). Making a question close itself would be a new mechanism. |
| R3 | p-ti6npmvown: the supervisor cannot reach `lead:SUPERVISOR` | **settled HR-D3; the live send is still to be proven** | The row (2026-11-26) records `mailbox send` refused `unknown-name`. Since then plan `261125-2313-head-communication-agent-to-agent` is `done`. On 2026-11-28 19:57 `fgos identity resolve lead:SUPERVISOR` answered `claude-f6jt@fg-server2` (liveness `unknown`), and `fgos mailbox list` has `forgent-claude-40 claude-f6jt@fg-server2`. `core/skills/fgos-supervisor/SKILL.md:164-168` still says SendMessage. |
| R4 | p-ti6npmvown vs the retirement of `lead:SUPERVISOR` | clear | `docs/platform/supervision/spec.md:276`: the manual session retires once the supervisor head runs one plan end to end alone. This fix adds only a skill line, so nothing outlives that session. |
| R5 | p-7yffe3obap: Miu acts far less than the supervisor | **settled HR-D4** | `plans/reports/` holds 497 `supervisor-2611*` and 12 `secretary-2611*` reports. The row names `p-dgs2lsfudr` (the secretary tick stops for hours) as a likely cause. That row belongs to `ds-aozqmqwk5h` (`q-swo2q2gvol`). |
| R6 | Authority owner of the "who may close" rule | clear | `fgos authority locate` gives a weak best match, `session-host/head-permissions.v1` (score 3). The rule actually lives in the questions crate (`may_close`). It is not a new component or decision kind, so no `declare` is needed. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
|---|---|---|---|
| HR-D1 | `cancel` also admits a caller holding the `supervisor` or `secretary` head role, on any open or answered question. `ack` keeps today's rule. The existing cancel record (`by`, `reason`) is the audit trail, and no owner answer is written. | 1-2 | §3 R1; owner 2026-11-28 20:04 "yes allow them" |
| HR-D2 | No question closes itself. The supervisor's wake drain cancels open questions whose `ref` plan is `done`, as a skill step with no new code. | 1-2 | §3 R2; owner chose HR-D1 over the self-closing alternative |
| HR-D3 | The supervisor skill's route for refused work is `fgos mailbox send --to lead:SUPERVISOR`, proven by one live send. The owner question stays the fallback. | 1-2 | §3 R3, R4 |
| HR-D4 | Miu's low activity is first proven from read-only evidence. A tick or wake cause goes to `ds-aozqmqwk5h`; a charter or skill cause is fixed here. | 1-2 | §3 R5 |

## 5. Q&A log

- 2026-11-28 19:58 +07 — Shaper opened the discussion from the secretary's priority report (wave 1 item 6). Scouted the
  three rows, the `may_close` rule, the supervisor skill's lead:SUPERVISOR route, the mailbox list and the report
  counts. Recorded the leans R1-R5. Asked the owner in the live chat whether the supervisor and Miu may cancel questions
  they did not ask, or whether a question on a done plan should close itself.
- 2026-11-28 20:04 +07 — Owner: "yes allow them". The shaper minted HR-D1 to HR-D4 (each lean held across rounds 1-2
  without revision), wrote the hand-off block and settled the discussion.

## 6. Thiết kế đã chốt {#design}

Three small changes, each through a door that already exists.

- **Close a moot question (HR-D1, HR-D2).** In `packages/questions/rust/src/usecase.rs`, the shared `may_close`
  splits. `ack` keeps today's rule: the asker session, the same `head:` role, or any head for a migrated or role-less
  question. `cancel` takes that rule and also admits a caller holding the `supervisor` or `secretary` head role. The
  cancel event already records `by` and `reason`, so the closer is auditable and no owner answer appears. The supervisor
  skill's wake drain gains one step: list open questions whose `ref` plan is `done`, and cancel each with a reason
  naming the plan.
- **Reach lead:SUPERVISOR (HR-D3).** The supervisor skill names `fgos mailbox send --to lead:SUPERVISOR` for work its
  cage refuses. Mail now goes through the request socket (plan `261125-2313`), and the session has a mailbox row. One
  live send proves the route. If no `lead:SUPERVISOR` is live, the skill's existing owner-question fallback applies.
- **Miu's low activity (HR-D4).** A read-only evidence note compares both heads' wakes, ticks and acts over one window.
  The fix follows the cause: a tick or wake cause goes to `ds-aozqmqwk5h`, and a charter or skill cause is fixed here.

```mermaid
flowchart LR
  Q[open owner question] -->|asker, same role, or supervisor/secretary| C[questions cancel --reason]
  C --> E[questions.cancelled: by + reason, no answer]
  S[confined supervisor: refused job] -->|mailbox send| L[lead:SUPERVISOR]
  S -->|not live| O[owner question]
```

## 7. Danh mục hạng mục / task {#tasks}

### Close a moot question {#task-cancel-moot}
- Goal: p-kihregmfxm (HR-D1, HR-D2). §6 first bullet. Sibling of nothing, so it can run in parallel with the others.
- Draft verify: `cargo test -p fgos-questions` with one owning test in which a supervisor-role session cancels a
  question whose asker session has ended. It asserts the record names the supervisor and the reason, that no answer
  event is written, and that ack by the same caller is refused `not-asker`. Plus the supervisor skill's drain step.

### Supervisor reaches lead:SUPERVISOR by mail {#task-reach-lead-supervisor}
- Goal: p-ti6npmvown (HR-D3). §6 second bullet. It edits `core/skills/fgos-supervisor/SKILL.md`, as does the drain step
  above. Put both in one phase, or order them, to avoid a same-file collision.
- Draft verify: a live `fgos mailbox send --to lead:SUPERVISOR` from a confined supervisor head that the session
  receives, then `npm run build:skills`.

### Prove why Miu acts less {#task-miu-activity}
- Goal: p-7yffe3obap (HR-D4). Read-only evidence over one window, then a fix here or a hand-off to `ds-aozqmqwk5h`.
- Draft verify: the evidence note exists in the plan directory and names the cause with its counts.
