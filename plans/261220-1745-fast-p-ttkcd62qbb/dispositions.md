# Dispositions: validate-plan of case wf-run-1797770881753-970861e0

Run unit-run-1797774245493-5e29ff47 (2026-12-20, outcome findings; reviewer and red-team concur).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The Event Store read path (open_store, read_checkpointed) takes no lock, so a lock-holding test cannot exercise the deadline | accepted | Slice brief now proves the deadline in-process through an injected stream reader (a plain parameter, no test flag); no lock-holding test |
| 2 | "Built a checkpoint" is not observable within the three files: StoreLog::envelopes discards result.checkpoint | accepted | Widened apps/fgos/src/wiring/identity_log.rs (4 files, under the fast-lane cap of 6); every caller moves with the return shape |
| 3 | apps/fgos is a binary crate; no injectable seam from tests/ | accepted | Unit tests in questions_hook.rs carry the deadline proof; tests/questions_hook.rs keeps the end-to-end wiring proof |
| 4 | (red-team) topology_at runs outside the proposed worker | accepted | The whole stream read, topology_at included, runs under the deadline |
| 5 | (red-team) a process exit mid-read might leave a partial checkpoint | accepted | Slice confirms checkpoint writes are atomic or verified; reports otherwise without widening |
| 6 | (red-team) friction I/O after the deadline adds time | accepted | Recording is bounded or skipped on timeout |

Row p-ttkcd62qbb's "a test with a held store lock" is read as its intent (the hook returns within the deadline while the store is slow); the lock form is unsatisfiable on today's read path (finding 1).

## Second validate-plan

Run unit-run-1797783163527-834714ee (2026-12-20, outcome findings; reviewer and red-team concur on 1 and 2).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 7 | Changing StoreLog::envelopes' return shape touches 9 files, past the fast-lane cap | accepted (supersedes the action of 2) | receipt_fold calls the existing StoreLog::read_stream made pub(super), keeping the STREAM filter; envelopes and its callers unchanged; still 4 files |
| 8 | record_unless_recent scans the whole friction store before writing, so it is not bounded | accepted | Recording runs on its own thread with a bounded wait (about 500 ms) and is dropped past it |
| 9 | The post-tool-use event writes through answer_from_tool_result without a deadline | deferred | Outside this row's done-when (the receipt read); the slice scopes receipt_view only |
| 10 | (validated) checkpoint writes are atomic and verified on load | accepted | No extra care for a timed-out worker; brief step 4 updated |

## Third validate-plan

Run unit-run-1797783659330-8988b0f9 (2026-12-20; producer: no code-level blocker; reviewer: one finding; red-team: six gaps, structure holds).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 11 | (reviewer) The phase file still says Parked while the plan runs | accepted | Park line replaced by a Lifted line naming q-ru5esxd7ar, the case and row p-xwdn7jbma3 |
| 12 | checkpoint.written means a new certified checkpoint was saved, not "built" | accepted | Cause named "checkpoint written" |
| 13 | Unit tests cannot prove the printed notice (run and caller_of are not injected) | accepted | Unit tests prove receipt_view's return; printing stays with the end-to-end test |
| 14 | The deadline does not bound caller_of or the transcript read | rejected | Both are local reads, not the Event Store; the row's stall is the store read |
| 15 | A stale cached view can re-notify on prompt events | rejected | A notice repeats until ack today; unchanged behaviour |
| 16 | Tool-use wait deferred | deferred | Same as 9 |
| 17 | Worker panic, orphaned git children, friction dedupe unspecified | accepted | Panic or dropped sender falls back; children end with the process; dedupe window about 10 minutes |

## Fourth validate-plan

Run unit-run-1797813306893-15e0b6e2 (2026-12-21; producer: pass, no blocker; reviewer: two findings; red-team: one gap in round 1, pass in round 2). The owner granted validateApprove for the four writes.

| # | Finding | Disposition | Action |
|---|---|---|---|
| 18 | The friction row's FrictionInput values are not named, and an invalid one is dropped unseen by the fail-safe write | accepted | Brief names published values (kind instability, layer state, disposition advisory, producer questions-hook, three error classes) |
| 19 | No proof that a slow or timed-out read records friction | accepted | A pure function returns the FrictionInput; unit tests cover the three causes and the fast case and validate each input with validate_record_input |
| 20 | A timed-out cold read never writes its checkpoint, so it can repeat | accepted as known limit | The questions-reader checkpoint is shared with fgos questions, value_signals and backlog checkpoint, which warm it; the timed-out friction row makes a repeat visible |

## Fifth validate-plan

Run unit-run-1797813780964-ca5d3a27 (2026-12-21; producer: pass, no blocker; reviewer: findings both rounds; red-team: findings both rounds).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 21 | Brief step 2 still asks unit tests to prove the printed notice, against 13 | accepted | Step 2 now says receipt_view returns the cached view or None |
| 22 | The four code writes are not in the plan footprint | rejected | Widened through fgos supervisor widen (c-2739-1797765547328, c-17371-1797783134891), pending the next checkpoint render; covered by the owner's validateApprove grant |
| 23 | Acceptance 1 still names a held-lock test | rejected | Read by intent, see the note above; a sleeping reader stands in for a stalled store |
| 24 | The hook would write a friction record although documented as writing none | rejected | The row's Done-when requires the friction row; best-effort and bounded |
| 25 | The overall budget is unnamed; friction often dropped on timeout | accepted | Budget named: deadline about 2 s plus friction wait at most about 500 ms |
| 26 | Cold read never warms the checkpoint; e2e may flake near the deadline | accepted as known limit | Same as 20; the e2e stream is small |

## Sixth and seventh validate-plan (case wf-run-1797816584790-46888ae5)

The sixth pass (unit-run-1797816620230-3c6ccc1b) had all seats pass but was refused `receipt-evidence-missing`: no seat scored the reality gate. The seventh (unit-run-1797816843382-c0d32b7d) asked for the realityGate shape and reached `plan-validated`; the red-team passed, the reviewer raised:

| # | Finding | Disposition | Action |
|---|---|---|---|
| 27 | No impact-analysis posture recorded | accepted | Posture: degraded (GitNexus index stale). Blast radius cross-checked with rg: receipt_view and receipt_fold have one caller each (questions_hook.rs:239); read_stream only widens visibility inside identity_log.rs's module (callers at 116, 212, 241 unchanged) |
| 28 | Acceptance 2 names no executable pre-land command | accepted | The pre-land verification of domains/coding/AGENTS.md is run by `fgos workflow gate` (capability verify) plus `fgos coding verify --base main` before `fgos land` |
