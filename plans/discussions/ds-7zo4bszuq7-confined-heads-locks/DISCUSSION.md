---
id: ds-7zo4bszuq7
title: "Confined heads never need the owner because of a lock or a read-only state path"
status: settled
domain: coding
source:
  - p-btxvtb34u3
  - p-mqflawmhp6
  - p-5a6z5fuoq2
  - p-dbh2oykqk5
created: 2026-11-28
---

discussion: settled

# Confined heads and locks

## Hand-off to the planner

- **Outcome:** a confined head never needs the owner because of a lock or a read-only state path. Every lock or
  state-write problem ends without the owner: it waits and goes on (busy), it gets a refusal naming the real cause
  (broken), or it does not happen (no state write inside the cage). Full shape: §6.
- **Where:** holder-lock (`packages/holder-lock/rust/src/scope.rs`, `port.rs`), land (`packages/supervision/rust/src/land.rs`,
  `src/runner/merge.mjs`), head request socket (`packages/run-supervisor/rust/src/head_request.rs`),
  session write publish (`apps/fgos/src/wiring/session_write_publish.rs`), question-store read path, head skills
  (supervisor, lead, secretary, shaper). Owning authority not located (`fgos authority locate` gave no strong row):
  the planner confirms whether a `fgos authority declare` is needed (R5).
- **Constraints:** the cage only narrows, never a new writable path; no persona gains verbs beyond the socket move;
  waiting is bounded by one stated ceiling; cage bind code (`src/runner/dispatch/confinement/**`) belongs to draft
  plan 261124-1853-confinement-to-rust, never a second owner.
- **Non-goals:** making main less busy; reaching `lead:SUPERVISOR` (p-ti6npmvown); disk-space and `git recover`
  incidents; widening persona permission rows.
- **Acceptance criteria:** §6 list, marks confirmed by the owner in round 4 (1, 2, 3, 5, 6, 7 `[core]`; 4 `[debt-ok]`).
  Criterion 8 (`[core]`, same class "a head cannot run its own granted verb") was added from the secretary's seed
  after the owner's round-4 answer; it only re-proves and closes two rows, so it does not change the approved goal.
- **Owner questions this closes (cited, not sources):** q-l3ofaoidii, q-n3ewcrasqv.
- **Seed:** the secretary seeded this discussion in the main checkout (untracked, 2026-11-28 19:27) from owner order
  `plans/reports/secretary-261128-1630-priority-order-autonomy-and-landing.md` item 1: "one narrow plan, one root;
  not the big plan 261124-1853". This shaper did not see the seed until the land; the owner widened the scope in
  round 2 (D1, close the whole class), and the plan stays separate from 261124-1853 as the seed asked.
- **Open points that block only part:** R8 (cause of `write-git-unavailable`) is a diagnosis step inside
  task-write-git; R5 authority row; R6 sequencing of AC4 with plan 261124-1853.
- **Tasks:** §7.

discussion: settled

## 1. Trạng thái hiện tại

Round 2 (2026-11-28). The owner chose outcome A: close the whole class, not single failures (R1; provisional
until it holds another round, then D-ID). Diagnosis of R3 split the "lock" refusals into three different causes:

1. **Busy, misnamed.** `lock-acquire-unavailable` is the holder-lock's prefix for every non-acquired outcome
   (`Held`, `Timeout`, `Unavailable`; E7). The traced lead `land` was `Timeout { waited_ms: 0 }`, a busy merge slot,
   and supervisor run logs show `session write` refused `merge-slot-busy` again and again (E8). The claim in
   q-l3ofaoidii that the merge-slot lock is read-only in the cage is not supported: the forwarded widen runs
   unconfined (E4). Heads cannot tell busy from broken, so they escalate a wait as an owner question.
2. **Unconfined host failure.** `write-git-unavailable` (q-n3ewcrasqv) is raised by the run supervisor's own
   `session write` publish when `GitDriver::new` fails (E9). That runs outside the cage; its cause is not recorded.
3. **Real in-cage write.** Read verbs that write state inside the cage: the question-store cache view (R4, seen this
   session) and `.fgos/locks/.hot.tmp-*` for `fgos answer` (p-btxvtb34u3).

Round 4 (2026-11-29): SETTLED. Owner confirmed the acceptance criteria marks (A); D1-D4 minted; §6 is final;
handed to a planner.

Round 3 (2026-11-29): draft design and acceptance criteria written in §6, tasks in §7. Found that land's abandon
step takes a lock with no wait and so turns a clean failure into a lock error (E10), and that draft plan
261124-1853-confinement-to-rust owns the cage bind code (R6). Waiting on the owner: confirm the [core]/[debt-ok]
marks of §6's acceptance criteria (asked in conversation, round 3); then the discussion settles and goes to a planner.

## 2. Mục tiêu & đề bài

Heads run inside a bwrap cage: the root filesystem is read-only, and the launch binds writable only the head's
own grant (for a shaper `plans/discussions` of its worktree, the outbox, `.fgos/locks/mailbox.lock`,
`.fgos/runtime/mailbox`, its private home) plus its request socket read-only (E1). Anything else a head needs is
asked of its own run supervisor over that socket, which checks the persona's row in the head permission table and
runs the host `fgos` outside the cage (E2-E4). In practice heads still meet lock and write refusals on routine
work: the supervisor's and a lead's `supervisor widen` refused `lock-acquire-unavailable` on the merge-slot lock
(q-l3ofaoidii), a supervisor's widen refused `write-git-unavailable` (q-n3ewcrasqv), leads' `land` failing
`lock-acquire-unavailable: Timeout { waited_ms: 0 }` (E5), the secretary's `fgos answer` failing EROFS on
`.fgos/locks/.hot.tmp-*` (p-btxvtb34u3), question-store reads trying to install a cache view on a read-only path
(p-mqflawmhp6, seen again in this session), and earlier the mailbox record lock (p-rchuoa2v3k, fixed by binding the
lock file into the cage). Each one turns into an owner question or a hand relay to the unconfined `lead:SUPERVISOR`,
which is itself often unreachable (p-ti6npmvown). That runs against product priority 2 (release the owner from
waiting) without loosening the trust boundary the cage exists for. The discussion has to settle what outcome is
wanted, which lock-taking work belongs inside the cage and which goes through the socket, and what proof shows the
class is closed rather than one more instance patched.

## 3. Vấn đề rõ / chưa rõ

| Row | Point | State | Evidence / blocks |
| --- | --- | --- | --- |
| R1 | Outcome scope: close the class (no routine head verb needs the owner because of a lock or a read-only state path) vs. fix the listed failures one by one | answered round 2: close the class (owner, A); provisional until it holds another round | Four open owner questions are this class: q-l3ofaoidii, q-n3ewcrasqv, q-ftnqwtc2hn (relay because lead:SUPERVISOR cannot be reached), q-kmo7m6h2ga/q-yd6y7264jj partly |
| R7 | Busy lock: a head verb that meets a held lock should wait or queue for it, and the refusal must name busy apart from broken, so a head never turns a wait into an owner question | open, shaper leaning yes (inside the approved goal) | E7, E8. Merge slot is hot: main took ~21 commits/hour on 2026-11-25 (rule writes-to-main) |
| R8 | `write-git-unavailable` from the run supervisor's `session write` publish: why `GitDriver::new` fails outside the cage | open, needs diagnosis | E9; the cause string is not in q-n3ewcrasqv |
| R2 | Mechanism per lock: (a) every state write a head needs goes through the request socket, run unconfined after the permission-table check; (b) bind the specific lock file or store writable into the cage, as was done for `mailbox.lock` | leaning (a), decided by the shaper and reported to the owner in round 2 (it narrows the cage, never widens it, so no owner question; (b) would widen a trust boundary and need one). Under (a) the existing `mailbox.lock` bind moves behind the socket too (one door, L10). Becomes a D-ID if it holds next round | E1 shows (b) already used for the mailbox; E3/E4 show (a) is the default door. Trade-off: (b) widens the cage per path (a trust-boundary change, owner question per the ready-plan rule); (a) keeps the cage but every caller must use the socket |
| R3 | Diagnosis: which reported refusals are really in-cage writes, and which are unconfined verbs failing for another reason | open, needs a diagnosis unit | E4: forwarded verbs run unconfined with `FGOS_CONFINED` removed, so a widen forwarded by a supervisor head should not see a read-only lock; E5: the lead `land` failure is a zero-wait timeout (contention), not EROFS; E6: no head ticket exists for a forwarded widen (only `node` verbs write tickets), so the widen refusals are not yet traceable |
| R4 | Read verbs that try to write (question-store cache view, `.hot.tmp`) | open | p-mqflawmhp6, p-btxvtb34u3; this session's `fgos questions` printed `questions.json: durable install failed ... Read-only file system` |
| R5 | Which authority owns "what a confined head may write": the session-host permission table (`packages/session-host/contracts/head-permissions.v1.json`) or the confinement policy (`packages/execution/contracts/confinement-policy/`) | open | `fgos authority locate` gave no strong row (best: `agent-mailbox`, low). Record whether an `authority declare` is needed once the shape settles |
| R6 | Relation to plan 261124-1853-confinement-to-rust (draft) and ds-4qpcunq7n7 | open | p-btxvtb34u3 already points to that plan; avoid a second owner of the same cage change |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
| --- | --- | --- | --- |
| D1 | Close the whole class: no routine verb of a confined head needs the owner because of a lock or a read-only state path | rounds 2-4 | owner, round 2 (A) |
| D2 | State is written only through the request socket; read verbs never write inside the cage; the cage gains no writable path, and the mailbox binds move behind the socket | rounds 2-4 | shaper, reported round 2, held |
| D3 | Busy and broken are two named refusals; a busy lock waits on the request ticket up to one ceiling, cleanup steps included | rounds 3-4 | shaper, round 3, accepted with the criteria |
| D4 | Acceptance marks: criteria 1, 2, 3, 5, 6, 7 `[core]`; 4 `[debt-ok]` (waits on plan 261124-1853) | round 3-4 | owner, round 4 (A) |

## 5. Q&A log

- 2026-11-28 12:30 (round 1, shaper): opened the discussion from the slug only. Scout evidence:
  - E1: this head's envelope `containment.bwrapPrefix` (`.fgos/assignments/head-shaper-confined-heads-locks-1/runs/01/envelope.json`): `--ro-bind / /`, writable binds for `plans/discussions` of the worktree, the outbox, `.fgos/locks/mailbox.lock`, `.fgos/runtime/mailbox`, the private home; request sockets bound read-only.
  - E2: `packages/session-host/contracts/head-permissions.v1.json`: per-persona rows decided allow | ask | deny; `supervisor widen` is `allow` (forward) for supervisor and `allow` (node) for lead since ce89513cc5 (2026-11-27 10:06).
  - E3: inside a head, `fgos` is a shell function that routes through `FGOS_HEAD_REQUEST_SOCKET` (checked in this session: `type fgos`).
  - E4: `packages/run-supervisor/rust/src/head_request.rs` `forward`/`forward_exec`: the run supervisor runs the host `fgos` outside the cage, project root cwd, `FGOS_CONFINED` removed.
  - E5: `.fgos/runtime/head-tickets/lead-forgent-261127-1003-h2-ste-f47e4/c-34146-1795804104821.json`: a lead `land` failed `release abandoned attempt: lock-acquire-unavailable: Timeout { waited_ms: 0 }` (2026-11-27 18:30).
  - E6: head tickets are written only for `node`-policy verbs; no ticket records a forwarded `supervisor widen`.
  - Question put to the owner in conversation: R1.
- 2026-11-28 (round 2, owner): "A, close the whole class".
- 2026-11-28 (round 2, shaper): diagnosis of R3.
  - E7: `packages/holder-lock/rust/src/scope.rs` prints every `Acquire` failure as `lock-acquire-unavailable: {a:?}`; `Acquire` (`packages/holder-lock/rust/src/port.rs`) has `Held`, `Timeout`, `Unavailable`. `src/runner/merge.mjs` maps the prefix to a lock-held error.
  - E8: supervisor head run logs (`.fgos/assignments/head-supervisor-forgent-873|877/runs/01/supervisor.log`): `session write refused write-busy: merge-slot-busy` three times, and a backlog publish `not published merge-slot-busy`.
  - E9: `apps/fgos/src/wiring/session_write_publish.rs:164`: `write-git-unavailable` is the refusal when `GitDriver::new` or `resolve_repo` fails, in the run supervisor (outside the cage).
  - E10 (round 3): `packages/supervision/rust/src/land.rs:1250-1263` `abandon` calls `acknowledge_land` and maps its error to `release abandoned attempt`; the traced lead land failed there with `Timeout { waited_ms: 0 }`. Busy waits elsewhere already exist (`session_write_publish.rs`: 30 s, retries of 5 s up to ~60 s; `merge.mjs` waits by default), but they are shorter than a land holding the slot through its gates.
  - E11 (round 3): plan 261124-1853-confinement-to-rust (draft, blocked) has `src/runner/dispatch/confinement/**` in its footprint.
  - Not reachable from this cage: other heads' transcripts (their confinement homes are under each head's own `/tmp`), so the exact widen refusal text of q-l3ofaoidii stays unquoted.
- 2026-11-29 (round 3, shaper): draft design, criteria and marks put to the owner.
- 2026-11-29 (round 4, owner): "A, chốt đi". Settled.
- 2026-11-29 (round 4, shaper, at land): found the secretary's untracked seed in the main checkout (sources
  p-5a6z5fuoq2, p-dbh2oykqk5). Folded both in as criterion 8. E12: `functions fgos` in this head shows the shell
  integration sets `has_dir=1` when `FGOS_HEAD_REQUEST_SOCKET` is set, so `--dir` is no longer appended here.
  E13: this shaper's `fgos supervisor raise --kind coordination-help` was refused `host-output-unreadable`: the
  worktree "is a linked worktree whose .fgos/ ... is a real but disconnected snapshot" (the worktree holds an
  untracked `.fgos/installation` since its start). The land blocker went to the secretary by mail (a3bfbbbf954af678).

## 6. Thiết kế đã chốt {#design}

Settled round 4 (D1-D4).

**Outcome.** A confined head never needs the owner because of a lock or a read-only state path. Every lock or
state-write problem a head meets ends one of three ways, each without the owner: it waits and goes on (busy), it
gets a refusal that names the real cause and the verb that repairs it (broken), or it never happens (no in-cage
writes).

**Shape.**

1. *Busy is named apart from broken.* The holder-lock's `Acquire` outcomes reach callers as two codes, not one
   prefix: `lock-busy` (`Held`/`Timeout`, with the lock name, holder pid and holder verb when known) and
   `lock-unavailable` (`Unavailable`, with its reason, e.g. read-only). The catch-all `lock-acquire-unavailable`
   text is retired in the same change (L10).
2. *Busy waits on the ticket, not in the head.* A head's lock-taking verb (land, session write publish, widen,
   answer) already goes through the request socket and runs outside the cage. When the lock is busy, the request's
   ticket stays `running` and keeps waiting up to one stated ceiling; the head reads it with `request result`.
   Cleanup paths (land's abandon step) wait like any other step and never fail a run on a zero-wait try.
3. *State is written only through the socket.* Inside the cage `.fgos` stays read-only; a read verb writes
   nothing (no cache-view install, no `.hot.tmp`), and a write verb goes through the socket. The writable
   `mailbox.lock` and `runtime/mailbox` binds move behind the socket too, so the cage has one door for state.
4. *Host-side failures carry their cause.* `write-git-unavailable` and the like report the underlying error, and
   its present root (R8) is diagnosed and fixed.
5. *Skills say what to do.* Supervisor, lead, secretary and shaper skills treat `lock-busy` as "wait / read the
   ticket" and `lock-unavailable` as "raise coordination-help with the reason", never as an owner question.

```mermaid
flowchart LR
  H[confined head] -- read verb --> R[reads only, no write]
  H -- write / lock verb --> S[request socket]
  S --> RS[run supervisor, outside the cage]
  RS --> L{lock}
  L -- acquired --> OK[done]
  L -- lock-busy --> W[ticket waits up to ceiling] --> L
  L -- lock-unavailable + reason --> C[head raises coordination-help]
```

**Constraints.** No new writable path in the cage (the cage only narrows). No change to which verbs a persona may
run, beyond what the socket move needs. Waiting is bounded by one stated ceiling. Sequencing with draft plan
261124-1853-confinement-to-rust, which owns `src/runner/dispatch/confinement/**` (where the mailbox binds live):
the bind removal lands there or after it, never as a second owner (R6).

**Non-goals.** Making main less busy (rule writes-to-main owns that); reaching `lead:SUPERVISOR` (p-ti6npmvown);
disk-space and `git recover` incidents (q-kmo7m6h2ga, q-yd6y7264jj); widening any persona's permission rows.

**Acceptance criteria (marks confirmed by the owner, D4).**

1. [core] Every lock refusal a head can receive names busy or unavailable with its cause; `lock-acquire-unavailable`
   as one catch-all is gone.
2. [core] A head verb that meets a busy lock waits on its ticket up to the ceiling and then succeeds or says
   `lock-busy` with the holder; land's abandon step never fails on a zero-wait try.
3. [core] With `.fgos` read-only, every read verb of the head permission table runs without a write and without a
   warning (question-store cache view, `.hot.tmp`).
4. [debt-ok] The cage's writable `mailbox.lock` and `runtime/mailbox` binds are removed and mail goes through the
   socket (debt-ok because it waits on plan 261124-1853's footprint).
5. [core] The root of `write-git-unavailable` on `session write` publish is found and fixed, and the refusal carries
   the cause.
6. [core] One live check from a real confined head per cause passes: a write against a held merge slot waits and
   lands; a read verb under read-only `.fgos` writes nothing; `fgos answer` from a confined secretary records.
7. [core] The head skills tell a head what to do with each code, and none sends a lock refusal to the owner.
8. [core] From a freshly started head, a plain `fgos <verb>` reaches the window with no injected `--dir`
   (p-5a6z5fuoq2) and a lead's `supervisor raise` and `friction record` are accepted (p-dbh2oykqk5); each row is
   closed with that evidence, or fixed with one test if it still reproduces. A head whose worktree carries an
   untracked `.fgos/installation` still runs `supervisor raise` (E13). Evidence so far (E12): this head's
   shell `fgos` function already skips `--dir` when `FGOS_HEAD_REQUEST_SOCKET` is set.

## 7. Danh mục hạng mục / task {#tasks}

### Name busy apart from broken {#task-lock-codes}
Goal: shape item 1. D-IDs: none yet. Siblings: feeds task-busy-waits and task-skills. Verify draft:
`cargo test -p fgos-holder-lock` plus the merge.mjs lock-held route test.

### Busy waits on the ticket {#task-busy-waits}
Goal: shape item 2, incl. land's abandon step (`packages/supervision/rust/src/land.rs:1263`). Needs task-lock-codes.
Verify draft: a supervision land test with a held merge slot during abandon; a head-request ticket test that
waits then succeeds.

### No state writes in the cage {#task-read-only-reads}
Goal: shape item 3 (reads) and AC3. Independent. Verify draft: run each `read: true` / read-only verb of the head
table against a read-only `.fgos` fixture; no write, no warning.

### Mailbox behind the socket {#task-mailbox-socket}
Goal: AC4. Sequenced after or inside plan 261124-1853 (R6).

### Diagnose write-git-unavailable {#task-write-git}
Goal: AC5 (R8). Starts with a reproduction from the run supervisor of a head; independent.

### Re-prove the head's own verbs {#task-own-verbs}
Goal: AC8. Independent, small: run both from a fresh lead head; close or fix p-5a6z5fuoq2 and p-dbh2oykqk5.

### Head skills and live check {#task-skills-live}
Goal: AC6, AC7. Integration phase, last.
