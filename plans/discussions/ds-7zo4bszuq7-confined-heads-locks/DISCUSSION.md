---
discussion: open
id: ds-7zo4bszuq7
slug: confined-heads-locks
domain: coding
created: 2026-11-28
---

# Confined heads and locks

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

Open now: R2 (mechanism for cause 3), the waiting rule for cause 1 (R7), cause 2's root (R8). No owner question
parked yet.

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
| (none yet) | | | |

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
  - Not reachable from this cage: other heads' transcripts (their confinement homes are under each head's own `/tmp`), so the exact widen refusal text of q-l3ofaoidii stays unquoted.

## 6. Thiết kế đã chốt {#design}

Nothing settled yet. Regenerated in full once R1-R3 settle.

## 7. Danh mục hạng mục / task {#tasks}

Not yet: the shape is not concrete. A likely first entry is a diagnosis task for R3 (reproduce each reported
refusal from a confined head and name where it really fails), because the design in R2 depends on it.
