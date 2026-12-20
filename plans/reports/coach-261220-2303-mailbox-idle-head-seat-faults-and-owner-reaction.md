# Coach run — 2026-12-20 23:03 (+07), fg-server2

One run of the learning loop. Three problems worked, three proposals (all three up to the supervisor, none to the owner),
two signatures settled or carried, nothing edited in place: no rule text, no memory, no backlog row, no goal.

The run also closes the loop's own carried question `q-mrbgkg7glw` (problem 3): it **defaulted unanswered** at
2026-12-20T15:23Z, so its stated default applies — the guard paragraph stays unapplied and the signature is reported
again here.

## What this run read

- **Goal compass** — `core/skills/fgos-coach/references/goal-compass.md`. Goals used below: 1 Ship Faster
  (`core/instructions/product-priority-order.md:21`), 2 Release con người (`core/instructions/product-priority-order.md:22`),
  3 DoD (`core/instructions/product-priority-order.md:24`).
- **All nine observe definitions** (`fgos metrics query --def core/coach/observe/definitions`), then the reused
  definitions the compass names: `plan-no-progress`, `m2-owner-wait`, `m3-interventions`, `plan-lead-time`,
  `m7-first-pass`.
- **Friction store** — `fgos friction list --json` (553 unsettled records), `fgos friction rank --limit 15 --json`, and
  every case of the signatures worked below, read in full.
- **The doors' own counters** — `fgos mailbox status --json`, `fgos mailbox list --long`, `fgos config explain` for the
  three budget keys and the question deadline, `fgos questions` and `fgos questions --answered --json`.
- **Prior reports** — `coach-261220-2021-propose-reply-cap-keeper-mail-and-reaction-owner.md` and the supervisor wake
  that answered it (`supervisor-261220-2029-wake-coach-findings-routed.md`), so no problem is worked twice.

## How the three were picked

| this week | all time | class | layer → goal | worked? |
|---|---|---|---|---|
| 5 | 5 | `keeper-mail-sender-share-full` | runner → 1, 2, 3 | **yes, problem 1**: the door's own counters say the class is ~7× bigger than its records |
| 4 | 4 | `reviewer-seat-invalid-agent-result-claim` + `fast-lane-frame-spent-before-fix-unit` + `validate-findings-never-reaches-plan-validated` | runner / workflow → 1, 3 | **yes, problem 2**: one chain, one plan, four records, nothing filed |
| 19 | 26 | `wrong-language` 13, `misread-goal` 4, `unexplained-id` 9 (3 since 12-19) | owner-communication → 2 | **yes, problem 3**: still firing at 16:04Z, and its question defaulted |
| 13 | 14 | `main-checkout-dirty-overlap` | git → 1 | no: rows `p-kz4ijtwdda`, `p-6gir6iutxi` own it; last record 12-20T09:35 |
| 10 | 12 | `workflow-propose-output-truncated` | workflow → 1 | no: row `p-huxlfxjbmv` (P2, open) now owns it — settled as filed this run, step 7 |
| 3 | 3 | `checkpoint-row-invalid` | state → 1 | no: row `p-xq3shspjlt` (P1) filed 12-20T07:43; today's 14:25 record names a second cause (a checkpoint for a `coordination-help` event), worth watching, not a second mechanism |
| 18 | 31 | `land-gate-failed` | git → 1 | no: row `p-ein2j3mkf7` closed 12-19, no record after 12-16 |
| 9 | 18 | `git-output-limit` | git → 1 | no: row `p-w5meuxhkgy` closed 12-15, no record after 12-15T03:06 |
| 7 | 7 | `merge-consent-missing` | git → 1 | no: the Iron Law doing its job; no lost work in any record |
| 6 | 6 | `land-conflict-aborted` | git → 1 | no: doctrine already names the repair; the twice-refused rule at `packages/land/rust/src/land.rs:1559` |

`misread-goal` and `wrong-language` share one producer (`owner-reaction-hook`), so they are counted as one problem, not
two; splitting them would spend two of the three slots on one software fault.

---

## Problem 1 — one idle head holds 33 messages for 36.5 hours, and every sender behind it is refused

**Signatures** `keeper-mail-sender-share-full`, layer `runner` (4 records) and `workflow` (1), producer `supervisor`,
disposition `advisory`, `frictionKind` `instability`. 5 records all time; last 2026-12-19T22:47:29Z.
**Goal** Ship Faster (`core/instructions/product-priority-order.md:21`) — every refused mail is a wait or a retry —
and DoD (`:24`) — two of the five records name a finished unit whose result never reached the record. It is also
goal 2 (`:22`): the head holding the queue is the owner's own front session.

**What happens.** Every record is the same refusal, `sender-share-full (per_sender=10)`: a sender may hold 10 unread
messages with one recipient (`packages/mailbox/rust/core/src/policy.rs:564`), and keeper notices go out from an
identity that is not registered, so they share one sender key (`packages/mailbox/rust/core/src/counters.rs:15`).

**Why the class is much bigger than five.** At 2026-12-20T16:00:46Z `fgos mailbox status --json` reports:

- **33 pending**, oldest **82,416,251 ms (22.9 h)**;
- one head undrained: `forgent-claude-94`, Identity `claude-2cik@fg-server2`, role **`head:secretary-miu`**,
  **33 pending**, **last drain 131,476,775 ms ago (36.5 h)**, `tier=turn`;
- refusals, door's own count: **`sender-share-full` 24**, `notice-undeliverable` 13, `notice-expired` 38,
  `unknown-name` 434, `record-ttl` 94;
- **`offeredUnanswered` 64 of 64** — every mail the door printed was never answered;
- `hookLockBusy` 23, last hook outcome `record:lock-busy`.

A `tier=turn` head drains on its next turn. A head with no turn open drains nothing, and the sender's share then
refuses the eleventh message to it, so the queue is not a backlog of one recipient — it is a blind spot for the whole
front door. `docs/platform/agent-mailbox/spec.md` §6.1 is the contract the door cites for these signals; none of them
has a threshold yet, which is why a 36.5-hour stall reads exactly like a healthy record.

**Where it stands in the backlog.** Three rows touch it and none of them owns the whole behaviour:

- `p-whvn2fgyep` (P2, proposed 2026-11-19, unclaimed) — its title carries the owner's own words, "anh chưa cảm nhận
  mailbox reliable và nó đang bị trễ", and its **Done when** asks exactly for what this run measured: latency and loss
  with numbers before any change. A month later the row is unclaimed and the numbers are worse.
- `p-5lzbe67n7y` (P2) — only the answered-question half (a resume refused `sender-share-full` is dropped).
- `p-7r4yxkqx3e` (P1) — waking an idle head through `session type` or `mailbox --wake`.

The previous run asked the supervisor to widen `p-5lzbe67n7y` to the undrained-head half; the supervisor mailed that
request to `head:secretary-miu` (mail `f0e4b873ca3c4769`) on 2026-12-20, and that head has drained nothing for 36.5
hours, so the request is most likely sitting in the pile it describes. That is not a reason for a fourth request: it is
the proof that the mechanism, not the message, is the defect.

**Proposal 1 (raised, not applied).** One mechanism answers all three rows, so the umbrella row is planned, not a
fourth row written: a queue that drains without the recipient's next turn (or a keeper that opens one), a refusal that
names the undrained recipient and its age so the sender knows why, and a share that is measured rather than the
placeholder 10. Raised as `coordination-help` naming this report, `p-whvn2fgyep` and the numbers above. Priority and
any row retitle are product facts, so the planner and the secretary decide them, not the coach.

---

## Problem 2 — a reviewer seat's contract fault spends a fast-lane plan's whole frame, and the evidence is thrown away

**Signatures** `reviewer-seat-invalid-agent-result-claim` (1, layer `runner`), `fast-lane-frame-spent-before-fix-unit`
(1, layer `workflow`), `validate-findings-never-reaches-plan-validated` (2, layer `workflow`). Producers: `lead`.
4 records this week; 2026-12-20T08:25Z, 10:32Z, 12:49Z and 2026-12-19T18:49Z.
**Goal** Ship Faster (`core/instructions/product-priority-order.md:21`) — a plan's dispatch budget is spent and the
change has to be escalated off the lane — and DoD (`:24`) — a validated result never reaches `plan-validated`, so the
record says nothing happened when the work was done.

**What happens, in one chain, on one plan.** Plan `261220-1505-fast-p-e3tmgbbeuw`:

1. `validate-plan` with pattern `reviewed` binds the reviewer seat to executor **xai (grok-4.3,
   `roles.reviewer.prefer`)**. Twice (units `unit-run-1797758925117-3fd38a4b`, `unit-run-1797759423197-633c8a21`) the
   reviewer wrote an `agent-result.json` that failed the claim schema; the unit settled `policy-refusal`
   (`invalid-agent-result-claim`) and **`plan-validated` stayed unreached although the producer passed and the
   reviewer's own report said READY WITH CONSTRAINTS**.
2. The rejected claim **is not kept**, and the settle record carries a constant line — "agent-result.json was present
   but failed schema validation" (`packages/execution/rust/src/run_result/writer.rs:370`, refusal at `:181` and
   `:220`) — so neither the file nor the schema error can be inspected afterwards.
3. Those two refusals plus one park/lift cycle spent the **8-dispatch frame** (0 dispatches and 2 mutating dispatches
   left). The plan's one allowed fix unit — a **rustfmt** hunk — was refused `frame-exhausted`
   (`packages/workflow/rust/src/start.rs:401`), and a reviewed, test-passing change was escalated off the fast lane.

**The same signature has a second, independent cause.** Plan `261219-0124-macos-holder-lock-driver` ran `validate-plan`
three times; each pass settled outcome `findings`, and the third said the plan, dispositions and slices were executable
as written with only caveats a Linux seat cannot clear — yet `plan-validated` stays unreached for a `findings` outcome,
so `implement-item` is refused `entry-milestone-unmet`. And plan `261220-1505` also hit a third door: `fgos gate check
--gate validateApprove` answers `ask` (size-not-covered, open-items) for a fast-lane plan tied to a backlog row,
because a lead holds no gate grant, which parks it on owner question `q-yc3up3cqem`.

**Why it is not already filed.** The nearest rows are `p-kijsxfuiy5` (a reviewer seat does not fail over when its
*credential* refresh fails) and `p-3garyquwvj` (a fast-lane lead loops in `validate-plan` on a reality-gate mismatch).
Both are the same family — one seat fault costing a whole case — but neither names this fault, the discarded claim, or
the frame accounting.

**Proposal 2 (raised, not applied).** Three small fixes, one chain, for a planner to shape:

- a unit settled `policy-refusal` from a contract fault **keeps the rejected `agent-result.json` and its schema error**
  in the run directory, and the settle record names the error instead of a constant line;
- a dispatch lost to a **seat's** contract fault does not count against the case's frame, or the fast-lane frame
  reserves its one fix unit so it cannot be spent before it is needed;
- a seat whose claim fails the contract **fails over to the next executor of `runner.roles.reviewer.prefer`** — the
  same failover `p-kijsxfuiy5` asks for on the credential path, so one mechanism answers both;
- and a `findings` outcome whose findings all carry a disposition reaches `plan-validated`.

Raised as `coordination-help` naming this report and the two neighbouring rows.

---

## Problem 3 — the owner-reaction producer counts words that are not the owner's, and its question defaulted

**Signature** `wrong-language` (13, layer `owner-communication`), with `misread-goal` (4, same layer, same producer) and
`unexplained-id` (9 all time, 3 since 2026-12-19). Producer `owner-reaction-hook`, disposition `advisory`. Last record
**2026-12-20T16:04Z** — four minutes before this run read the store.
**Goal** Release con người (`core/instructions/product-priority-order.md:22`), which the compass measures as the
frictions of layer `owner-communication` (`core/skills/fgos-coach/references/goal-compass.md:27`).

**What happens.** The hook matches its phrase list against the prompt it is handed
(`apps/fgos/src/wiring/owner_reaction_hook.rs:161`, `let signatures = matched(prompt);`) and records one friction per
matched signature. Of the 13 `wrong-language` records, 12 were handed a frame a program injected where the prompt would
be (a `<task-notification>` repeating a scheduled check, a `<pasted_content>` block) and the one real one was an
instruction ("reply in Vietnamese"), not a correction of an already-sent message. Two sessions carry 11 of the 13.
The `misread-goal` records come from the same producer, two of them from one of those same two sessions.

**Why the text still matters.** A phrase naming a language is not T9; T9 is the owner correcting a message already
sent (`core/skills/_shared/owner-communication.md:177`, tables T1–T12). The paragraph at `:179` says the list is
provisional and the coach refines it, and never says whose words count, so the producer is invited to read a
program's frame as the owner's reaction.

**The question defaulted.** The previous run put one guard paragraph to the owner as `q-mrbgkg7glw` at 13:23Z; it
inherited `watcher.questionDefaultAfterMinutes` = 120 (`core/config-standard/watcher.yaml:47`, an owner decision from
`q-kz3r3azmcc` option A) and defaulted at 15:23Z with no answer. Its default — "leave Proposal 3 unapplied and report
this signature again in its next run" — is what this section does. The question stays answerable; the coach does not ask
it a second time in the same breath.

**Proposal 3 (raised, not applied).** The code half needs no owner text, so it goes up rather than waited on: widen
`p-5yh2vvo5r6` (P2, proposed, "stops flagging unexplained-id on task notifications and generic Vietnamese words") from
one signature's frames to **which prompts are the owner's** — the hook skips every program-injected frame
(`<task-notification>`, `<system-reminder>`, `<pasted_content>`, a goal check-in repeating an earlier text, a brief an
agent wrote for itself) and drops the bare language word from the `wrong-language` phrase list in
`packages/observe/contracts/owner-signals.v1.json`. Raised as `coordination-help`. The **text half stays with
`q-mrbgkg7glw`**: the paragraph at `core/skills/_shared/owner-communication.md:179` is the owner's to approve, and any
planner picking up the code half must not duplicate it.

---

## Read, and not worked (with the reason)

- **`main-checkout-dirty-overlap`** (13 this week): rows `p-kz4ijtwdda` and `p-6gir6iutxi` own it; row
  `p-xq3shspjlt` (checkpoint row invalid, P1) is the same family and is filed.
- **`workflow-propose-output-truncated`** (12): row `p-huxlfxjbmv` (P2, open) owns the wall; two fast plans are still
  parked on it (`261220-1745-fast-p-ttkcd62qbb`, `261220-1821-fast-p-by4qglvlfb`), which is the planner's problem now,
  not a second diagnosis.
- **`checkpoint-row-invalid`** (3 today): row `p-xq3shspjlt` is filed for the fast-lane cause; the 14:25 record names a
  second cause (a checkpoint run for a `coordination-help` event), one record so far, watching.
- **`land-conflict-aborted`**, **`merge-consent-missing`**, **`land-gate-failed`**, **`git-output-limit`**: the door or
  an existing row owns each; no lost work in any of their records.
- **Retrospective family** (`retrospective-door-docDeferral` 64, `-routing` 29, `-freshness` 6, `verify-miss` 24): no
  record after 2026-09-11 or 2026-09-07. That is a retired loop's history, named so a later run does not re-rank it as
  today's top item.
- **Rule and memory curation (U13/U14)**: the counts part ran; the text part did not, because no rule or memory was
  chosen this run and the budget belongs to the three problems above. **125 of 274 needles show zero citations**, and
  none of those zeros is trustworthy yet: `transcript-citations` reports `transcript-scan-cut: read 52429951 bytes,
  cap 52428800 (coach.transcriptScanMaxBytes); 1161838770 bytes in 67 transcripts not read` (read as a group key,
  `--by fgos.observe.health.last_error`). No deletion is proposed from a count that cannot see its input.
- **The owner's load**: 9 questions open. Five of them (`q-u4vrdmzgfv`, `q-ywuqxeqprt`, `q-bxmxnspogs`,
  `q-sykfwliuxq`, `q-yn3yvgjer4`) belong to one plan's phases 07-10, and `q-rp3nworbp6` / `q-acv3hfhzhc` are two
  machine-state blockers for the same fast plan. Neither batch is the coach's to re-ask; both are already in the
  owner's queue.

## What answered `unmeasured`, and the views' gaps

- `m7-first-pass` answered **0 rows**: the metric has no records in the store, so first-pass yield is not measurable at
  all this run. Naming it, not guessing it.
- `friction-by-ref.v1` leaves **406** of 553 records out (no `ref:plan`); `friction-cases.v1` leaves **140** out (no
  producer); `friction-returned.v1` leaves **617** of 652 out (no class); `token-waste.v1` leaves **1664** of 1743 out
  (no plan ref). A producer that omits a ref or a class is invisible to the view that would judge it.
- The coach reference tells the reader to take a signature's resolve instant from `coach-outcomes.v1` or
  `friction-returned.v1`; `friction-returned.v1` answers 3 rows, so the before/after windows in problem 3 are read from
  the records, not the view.

## Judging the coach itself

- **The loop's own questions reach the owner badly.** Of the coach's last three questions, one is open a day
  (`q-k7ooonwdzc`), one was auto-cancelled twice before it arrived, and one **defaulted unanswered**
  (`q-mrbgkg7glw`). Measured against the owner's real cadence — 7 of the 22 questions answered in the last ten days took
  the owner **more than 2 hours**, one 16 hours — a 2-hour default is below the owner's own rhythm, so a question can be
  dropped before the owner's next visit. The standard 120 minutes is an owner decision (`q-kz3r3azmcc`), so this is not
  a fix to apply; it is a finding for the next run's batch, recorded as friction
  `question-defaulted-before-owner-visit`.
- **Two of this run's three problems are the same shape**: a machine fault that silently spends or loses a record
  (a mail in a queue nobody drains; a reviewer's claim thrown away). That is the loop's most useful output this week
  and it is not yet a rule anywhere.
- `coach-outcomes.v1` answered 38 rows. Nothing here is a claim that the coach's own proposals worked: proposals 1-3
  are the seventh, eighth and ninth findings of this loop handed to the supervisor, and none of the earlier ones is
  closed yet.

## Settled this run (step 7, before → after)

- `workflow-propose-output-truncated`: **settled**, `friction resolve --class workflow-propose-output-truncated --reason filed:p-huxlfxjbmv --by coach`, which wrote 7 resolution events; the unsettled view drops from 553 to 541 records and the class no longer appears in it. The row exists, is open, and names the refusal, so the records' job (notice → row) is done.

Carried on purpose, never closed as a wish:

- `keeper-mail-sender-share-full` (5) stays unsettled: its row covers one half, and problem 1 asks to widen first.
- `wrong-language` (13) stays unsettled: no row exists and the text half waits on `q-mrbgkg7glw`.

## Proposals, in one list

1. **Raised** — `coordination-help` `f64757a95daf8864`, problem 2: keep the rejected claim, do not charge a seat's
   contract fault to the frame, fail the seat over, and let a fully-dispositioned `findings` outcome reach
   `plan-validated`. Ref `plan:261220-1505-fast-p-e3tmgbbeuw`.
2. **Raised** — `coordination-help` `f8186c1f8c4b7266`, problem 1: the mailbox's undrained idle head, with the measured
   numbers (`p-whvn2fgyep`, `p-5lzbe67n7y`, `p-7r4yxkqx3e` are one mechanism). Ref `backlog:p-whvn2fgyep`.
3. **Raised** — `coordination-help` `f61c4a6266d1f922`, problem 3: widen `p-5yh2vvo5r6` to every program-injected frame
   and the bare language phrase. Ref `backlog:p-5yh2vvo5r6`.

No owner question is asked this run: the only text proposal this loop has is the one that just defaulted, and asking it
again an hour later would spend the owner's attention twice for one decision.

Two frictions recorded on this run itself, both on `case:coach-261220-2303`:
`rnd:33eecd01e7af4e96781cf11795dc045e` (`question-defaulted-before-owner-visit`) and
`rnd:7b9d1d97d1135a25702d911411b4edc6` (`question-origin-cannot-receive-writeback`). Both carry
`plan:261220-0011-head-grants-and-confinement-gaps` as a ref by mistake; that plan is not involved — ignore the ref and
read the subject.

One further obstacle closed in the same turn: `fgos supervisor wake`, tried once to make sure the three events reach a
supervisor, mints an owner grant question for a coach head rather than waking anything. The question it minted
(`q-cwfuqjoq42`) was cancelled in the same turn, so the queue keeps 9 questions, not 10. The coach did not retry; the
events sit on the supervision queue for the supervisor's own schedule.

**The answer write-back this run was told to make could not be made.** `q-mrbgkg7glw`'s ref names
`discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q2`, and that file has no `Q2` anchor; the coach's sandbox also
mounts the project root read-only except `plans/reports`, `.fgos/observe/private/coach` and its run outbox. Its outcome
is therefore written here and the question was **acked** (its default applies; the owner may still answer it), not
cancelled.

## Unresolved questions

- `q-mrbgkg7glw` — the guard paragraph — is answerable and unanswered; it was acked with its default applied. The coach
  has no way to put a defaulted question back in the owner's queue without asking it again; that gap is named above and
  left for the next run.

The coach stops after this report.
