# Coach run — 2026-12-21 09:28 (+07), fg-server

One run of the learning loop. Three problems worked, three proposals (two up to the supervisor, one owner question),
one signature settled, nothing edited in place: no rule text, no memory, no backlog row, no goal.

**Start ritual.** The handoff
`.fgos/runtime/session-rotation/coach-forgent/261218-1022-cmd17975.md` was read and checked against the repo: branch
`main`, the delta since the previous handoff is only `Rotation id: 26842dde2dc62124`, and `(none listed)` portfolio
files. `fgos questions` shows 9 open, `plans/backlog.md` unchanged in shape. **One question of this loop is pending and
was resumed here: `q-k7ooonwdzc`** (last run's proposal 1, the glob guard paragraph); it is past its stated default of
2026-12-21T08:00Z and still unanswered, so its default stands.

## What this run read

- **Goal compass** — `core/skills/fgos-coach/references/goal-compass.md`. Goals cited below:
  1 Ship Faster `core/instructions/product-priority-order.md:21`, 2 Release con người `:22`,
  3 DoD `:24`.
- **All nine coach views** (`fgos metrics query --def core/coach/observe/definitions`, 1271 rows together), then the
  reused definitions the compass names: `m2-owner-wait` (331 rows), `m3-interventions` (95), `plan-owner-wait` (95).
- **Friction store** — 1212 records, 216 classes (`fgos friction classes --json`), `fgos friction rank --limit 10`,
  and every case of the three signatures worked below, read in full.
- **The doors' own counters** — `fgos mailbox status --json`, `fgos questions --answered --json` (34 answered) with
  each question read through `fgos questions show` (the list view carries no answer), `fgos config explain
  watcher.questionDefaultAfterMinutes`, `fgos config explain coach`, `fgos friction rank`.
- **Prior reports** — `coach-261220-2303-mailbox-idle-head-seat-faults-and-owner-reaction.md` and the supervisor wake
  that answered it (`supervisor-261220-2315-wake-fg-server-rows-block-checkpoint.md`), so no problem is worked twice.

## How the three were picked

| count | class | layer → goal | worked? |
|---|---|---|---|
| — | *no signature*: mail offer latency, measured | runner → 1 | **yes, problem 1**: the view has numbers and no row has them |
| 1 | `question-defaulted-before-owner-visit` | owner-communication → 2 | **yes, problem 2**: the same signature now has a distribution behind it (331 questions) |
| 33 | `wrong-language` 16, `misread-goal` 6, `unexplained-id` 11 (5 unsettled) | owner-communication → 2 | **yes, problem 3**: one producer, still firing at 01:47Z today, and the record cannot be audited |
| 5 | `keeper-mail-sender-share-full` | runner → 1, 2 | no: row `p-5lzbe67n7y` owns it — **settled as filed this run**, step 7 |
| 2 | `validate-findings-never-reaches-plan-validated` | workflow → 1, 3 | no: last run's problem 2 raised it (event `f64757a95daf8864`); both records are older than that raise |
| 1 | `read-verb-filed-as-owner-question` | session-host → 2 | no: no row, but the fix is one contract row; kept below with the exact diff, not a slot |
| 1 | `checkpoint-row-invalid-cross-machine-pending-row` | state → 1 | no: the supervisor already raised owner question `q-xxfyqptgs4` |
| 2 | `metrics-kind-undeclared` | observe → 3 | no: the supervisor's own wake path, last run's report; the door refuses in the right direction |
| 64 | `retrospective-door-docDeferral` | workflow → 1 | no: rows `p-*` own it, no record after 12-17 |

`wrong-language`, `misread-goal` and `unexplained-id` share one producer (`owner-reaction-hook`), so they are counted
as one problem, not three; splitting them would spend all three slots on one software fault.

---

## Problem 1 — mail needs the recipient's next tool call, and the measured tail now sits one hour inside the 24-hour TTL

**Signature** none exists: no friction class names mail latency, and none of the 1212 records is one. This problem is
read from the door's own counters, which is why it was invisible to every earlier run.
**Goal** Ship Faster (`core/instructions/product-priority-order.md:21`) — every hour a message waits is an hour a
sender either waits or retries — and goal 2 (`:22`), because the recipient that is slowest is usually the owner's own
front session.

**What happens.** `fgos mailbox status --json`, 2026-12-21T02:17Z:

- `offerLatencyMs`: **n = 71, p50 = 16,177,521 ms (4.49 h), p95 = 67,513,737 ms (18.75 h), max = 82,631,938 ms
  (22.95 h)**;
- `queue.pending` 0 and `offeredUnanswered` offered 71 / unanswered 71 — every message that was offered in this
  record's life has no reply recorded against it;
- refusals: `record-ttl` 94, `notice-expired` 38, `sender-share-full` 24, `reply-to-not-offered` 22, `unknown-name` 436;
- `hookOutcome.reason` **`record:lock-busy`**, `hookLockBusy.count` 24;
- `crossMachine`: sent 2, offered 0, waiting 2.

**Diagnosis.** The delay is by design and the design says so: mail reaches a drained CLI only at that CLI's next tool
call, `docs/platform/agent-mailbox/spec.md:369` ("Every drained CLI is tier `turn` at V4: no wake channel exists yet…
an idle interactive recipient never sees a reply without wake until it runs a tool"), and the same document refuses to
claim more than emission, `:258` ("`offered` never claims that the model read the frame"). So 4.5 h is not a bug in
the delivery path; it is the shape of a recipient that idles. What makes it a problem now is where the tail has
landed: **max 22.95 h against a 24 h record TTL** (`docs/platform/agent-mailbox/spec.md:283`). The slowest measured
delivery already spends 96% of the message's whole life in the queue, and the `record-ttl` 94 plus `notice-expired` 38
say what happens to the next ones: the message is refused with a notice the sender may never read. Two cross-machine
messages are waiting with nothing offered at all, which is the same ceiling without a local drain to blame.

The 24 `record:lock-busy` hook outcomes are a second, independent loss on the same path: the hook that would offer
mail never gets the record's mutex, so those turns offer nothing and no counter says which messages lost a turn.

**Proposal 1** — raised to the supervisor (see Proposals). Target: `p-whvn2fgyep` ("Measure and fix mailbox delivery
latency and reliability", P2, proposed), which holds the measurement half of this problem and has never carried a
number. These numbers, the TTL margin and the hook lock are the row's measurement.

---

## Problem 2 — the question default expires inside the owner's own answer window, on 43% of questions

**Signature** `question-defaulted-before-owner-visit`, layer `owner-communication`, 1 record (this loop's own, last
run, still unsettled).
**Goal** Release con người (`core/instructions/product-priority-order.md:22`): ask only when it is really needed, and
let the answer arrive while it still decides something.

**What happens.** `m2-owner-wait` measures every asked→answered span; 331 questions have both ends:

- **median 80 min, p60 146 min, p75 5.6 h, p90 15.8 h, p95 26.3 h**;
- **142 of 331 (42.9%) were answered more than 120 minutes after being asked**; 57.1% inside 2 h, 81.3% inside 8 h,
  93.1% inside 24 h.

The default deadline is 120 minutes: `watcher.questionDefaultAfterMinutes` = 120, layer `standard`,
`watcher.yaml:47`, taken from owner question `q-kz3r3azmcc` (option A: the asker applies the stated default and goes
on). So on 43% of the questions that do get an answer, the answer arrives after the asker has already applied the
default — the owner's word lands where it no longer decides.

The same 34 answered questions show the other half of the cost. `fgos questions --answered --json` names 34, all
answered by the owner, and reading each through `fgos questions show` (the list view does not carry the chosen option)
gives: **33 of 34 the owner chose the option the asker had recommended** (`q-lt67lzxqcw` is the one exception: C over
A). A question whose answer is 97% predictable is a visit the system did not need to spend.

**Diagnosis.** Two mechanisms pull in opposite directions and both waste the owner: the deadline is shorter than the
owner's own rhythm, so half of the answered questions decide without them; and the asker still asks when it already
knows the answer. The number 120 was chosen before `m2-owner-wait` existed — the view arrived later with the observe
views — so it was never set against the distribution it now gives a name to. It is a standard config value, not a
locked law, so changing it is an owner decision and not the coach's: this run asks once, with the numbers, in the
five-part form.

**Proposal 2** — one batched owner question, `watcher.questionDefaultAfterMinutes` 120 → 480 (see Proposals).

---

## Problem 3 — the reaction hook counts a program's words as the owner's, and keeps too little of the prompt to prove it did

**Signatures** `wrong-language` 16 records (0 resolved), `misread-goal` 6 (0), `unexplained-id` 11 (6 resolved), all
producer `owner-reaction-hook`, layer `owner-communication`, kind `awkward`, disposition `advisory`.
**Goal** Release con người (`core/instructions/product-priority-order.md:22`) — this is the signal that tells the loop
the owner's message fell short; while it fires on the wrong input, every count built on it is noise, and goal 3
(`:24`), because a record nobody can audit is not evidence.

**What happens.**

- The producer hook (`apps/fgos/src/wiring/owner_reaction_hook.rs`) runs on `user-prompt-submit` (line 149) and matches
  its phrase list against the **whole payload `prompt`**, with no check of who wrote it (`matched`, lines 62-73;
  `has_phrase`, 50-59). Any frame the harness delivers through that path is read as the owner's words.
- 15 of the 16 `wrong-language` records are one session (`1ae01700-…`), whose retained input
  (`.fgos/observe/private/1ae01700-…jsonl`, 20 records, 2026-12-19T17:40Z → 2026-12-21T01:47Z) is **17 program
  frames**, not owner turns.
- **None of `wrong-language`'s three phrases appears anywhere in those 20 retained records.** That is a fault of the
  record, not a contradiction: `detail()` keeps only `head(prompt, DETAIL_MAX_BYTES / 2)` — **1024 bytes** of a prompt
  that is routinely several KB (`owner_reaction_hook.rs:94-101`, `packages/observe/rust/src/record/types/mod.rs:10`
  = 2048). The phrase that fired is usually past the cut, so a record cannot be re-derived, audited or refuted by
  anyone reading it later.
- Matching is byte-exact after `to_lowercase()` (line 63), so the same Vietnamese phrase carried in NFD form does not
  match what the contract holds in NFC: the class both over-counts (program frames) and under-counts (decomposed
  input) at once.
- The row that owns T3 already says the first half: `p-5yh2vvo5r6` — "The owner-reaction hook stops flagging
  unexplained-id on task notifications and generic Vietnamese words" (P2, proposed 2026-12-19). The widen ask from
  last run (event `f61c4a6266d1f922`, mailed to the secretary at 23:15) has not reached the row.

**Diagnosis.** One producer, three inputs it must distinguish and does not: the owner's own turn, a program frame
delivered through the same event, and the agent's own message echoed back (last run established the echo case for
`wrong-language`; this run establishes the frame case for 17 of 20 inputs and shows the record keeps too little text
to prove or disprove either). Nothing here needs a new mechanism: the row exists, and the surface is a filter plus a
record that carries the phrase it matched.

**Proposal 3** — raised to the supervisor: widen `p-5yh2vvo5r6` to the three items above (see Proposals).

---

## Read, and not worked (with the reason)

- **`read-verb-filed-as-owner-question` (1 record, 2026-12-13T16:25Z) and today's second instance.** A verb that a
  persona holds only as `read: true` refuses a read with `read-not-granted`; a verb **no** persona holds is `ask`, so
  the guard mints an owner question instead of refusing. The coach's `supervisor handled` did exactly that this run
  (`q-whkb6atqsr`, cancelled in the same turn; last run's `supervisor wake` did the same, `q-cwfuqjoq42`). The fix is
  one matching-matrix rule, not a per-verb grant; it is left for a run with a free slot rather than folded silently
  into another problem. It is recorded as a friction on this run's subject, not as a proposal.
- `validate-findings-never-reaches-plan-validated` (2, both older than last run's raise), `checkpoint-row-invalid`
  (owner question `q-xxfyqptgs4` open), `metrics-kind-undeclared` (the supervisor's wake counter — the door's refusal
  loses a metric, not a work item), `retrospective-door-docDeferral` (rows own it).
- **Supervision wakes.** Of 130 wakes after 2026-12-20T16:09, 45 `coordination-help` and 18 `session-no-result` ended
  `nothing-admissible`, 11 `coach-due` ended `nothing-admissible` under `held-no-ceiling`, 15 `coordination-help` ended
  `already-live`. All-time wake errors: `held-blocked` 15318, empty 12380, `held-other-machine` 4446,
  `held-max-leads` 1720, `held-no-ceiling` 780. That is a real queue-health story and it is not one of the three: the
  three slots went to mechanisms with a measured effect on the owner or on a sender.

## What answered `unmeasured`, and the views' gaps

- **No coach view answered `unmeasured`** this run: all nine returned rows (1271 together), and `m2-owner-wait`,
  `m3-interventions`, `plan-owner-wait` returned 331 / 95 / 95 rows.
- Gap (recorded as `coach-query-gap`, layer `tool`): `fgos questions --answered --json` lists 34 questions and carries
  **no** chosen option, so "which option did the owner pick" — the precedent step the skill asks this run to read —
  needed 34 `fgos questions show` calls.
- Gap (same friction): `fgos questions show --json` puts the answer at `answer` for some questions and at
  `question.answer` for others (`q-tjzfq5em4h` vs `q-iitfsbttyl`), so a reader that trusts one shape reads the other
  as unanswered.

## Settled this run (step 7, before → after)

- `keeper-mail-sender-share-full`: **settled**, `fgos friction resolve --class keeper-mail-sender-share-full --reason
  filed:p-5lzbe67n7y --by coach`. The row exists, is open and names exactly this refusal, so the records' job
  (notice → row) is done; 5 records unsettled before, 0 after.
- Carried, never closed as a wish: `wrong-language` (16) — no row yet, and problem 3 asks to widen the row that must
  own it; `question-defaulted-before-owner-visit` (1) — no row, and problem 2 asks the owner first.

## Proposals, in one list

1. **Raised** — `coordination-help`, problem 1: mail offer latency p50 4.49 h / p95 18.75 h / max 22.95 h against a
   24 h record TTL, 71 of 71 offers unanswered, 2 cross-machine waits, 24 `record:lock-busy` hook outcomes. Ref
   `backlog:p-whvn2fgyep` — these become that row's measurement.
2. **Asked** — one owner question, problem 2: `watcher.questionDefaultAfterMinutes` 120 → 480, with the measured
   distribution, options and a default, in the five-part form. Goal: Release con người
   (`core/instructions/product-priority-order.md:22`), the value taken from `q-kz3r3azmcc`.
3. **Raised** — `coordination-help`, problem 3: widen `p-5yh2vvo5r6` to (a) skip frames the owner did not write, by
   authorship, (b) record the matched phrase and its offset so a record can be audited, (c) match NFC-normalized text.
   Ref `backlog:p-5yh2vvo5r6`, with `apps/fgos/src/wiring/owner_reaction_hook.rs:50-73,94-101` as the exact surface.

## Unresolved questions

- `q-k7ooonwdzc` — the glob guard paragraph — is past its default and unanswered; its default applies and stays
  unapplied, and it is reported again here rather than asked again (asking twice spends one decision twice).
- `q-mrbgkg7glw` — last run's guard paragraph — is acked with its default applied and still has no write-back path in
  its ref; unchanged by this run.
- The coach has no way to put a defaulted question back in the owner's queue without asking it again; that gap stays
  open and is named, not worked.

The coach stops after this report.
