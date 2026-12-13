# Audit 1 — head request transport (`fgos request result` and tickets)

Date: 2026-12-13. Repo /home/vantt/projects/forgent. Read-only audit; nothing written to state.

## 0. One-line answer

`fgos request result` does not do any work itself. It is a waiter that polls a ticket file every 200 ms for up to 50 s,
and the ticket is the outcome of a `land`, `run`, `supervisor widen`, `session start` or `release run/check` running
detached somewhere else. It looks hung because (a) it prints nothing until it returns, (b) the ticket carries no progress
(not even the unit run id while running), and (c) the thing behind it is long (run median 4-9 min, branch land
median 3.4 min, tail 20-40 min) and fails about half the time.

## 1. What `request result` does, step by step

Two paths, the same Node code at the end.

**A. Confined head (the normal case: lead, supervisor, secretary, shaper, planner)**

1. The Rust host sees `request result` is a framed verb (`apps/fgos/src/routing.rs:712`, flags `wait` only at :748,
   arg build at :1006-1018) and sends one frame to the head's request socket. Client reply timeout 70 s
   (`packages/run-supervisor/rust/src/head_client.rs:16`).
2. The run supervisor's socket thread (`packages/run-supervisor/rust/src/head_request.rs:1904-1906`) runs
   `settle_dead_tickets` (:3676): flushes unstored final tickets, then for each `running` ticket of the caller's role
   (or just the named id) judges the runner process; a dead runner's ticket is rewritten `failed`/`runner-gone`. This
   check happens once, at the start of the call, not during the wait. `request result` bypasses the one-at-a-time
   `busy` slot (:1903 comment), so it can run while another request is busy.
3. `route_request` spawns a Node route child (`ENTRY = src/session-host/head-request.mjs`, :45), killed after
   `VERB_TIMEOUT` 60 s (:48).
4. Node `readTickets` (`src/session-host/head-request.mjs:621-646`):
   - no id: lists up to 50 tickets of the role, newest first (`LIST_MAX`, :130), returns at once;
   - with id: loop { read `.fgos/runtime/head-tickets/<role>/<id>.json`; build view (for a run ticket that already has a
     unitRunId it also reads the assignment summary each iteration); if `state != running` or deadline passed, return;
     sleep `RESULT_POLL_MS` = 200 ms (:128) }. Deadline = `min(--wait, RESULT_WAIT_MAX_S = 50)` (:127, :638).
     Default `--wait` = 0 (one read, immediate return).
5. The reply goes back as one JSON line. Nothing is written to stdout/stderr before that.

**B. Unconfined caller** (`bin/fgos.mjs:3310-3328`): needs `FGOS_HEAD_ROLE`, calls the same `requestResult` directly; no
dead-runner settle.

**Who must act for it to return `done`/`failed`:** nobody interactive. The ticket's detached runner
(`runTicket`, head-request.mjs:551-584, spawned by `startTicket` :295-310) runs the host verb with `spawnSync`
(timeout `RUNNER_TIMEOUT_MS` = 2 h, :131), captures all output in memory, and rewrites the ticket once at the end. So
the ticket settles when the underlying land/run ends. Not the supervisor wake, not a human, not another head. But:
- a `land` waits for the machine-wide merge slot behind other heads' lands (up to `BUSY_CEILING_MS` = 15 min,
  `packages/holder-lock/rust/src/lib.rs:18`);
- a `run` waits for a worker agent (claude/codex...) to finish the unit, then commit/verify.

**How agents are told to call it** (`plugins/fgOS/skills/fgos-lead/SKILL.md:65-69`): `--wait <s>` at most 50; "Never end
your turn while a run or land ticket is running: nothing wakes you when it settles. Repeat `--wait 50` ... If still
running after 18 waits, park the phase" (18 x 50 s = 15 min). Supervisor and shaper use `--wait 50`
(fgos-supervisor/SKILL.md:50, fgos-shaping:65), release reads use `--wait 30` (supervisor:155, secretary:91).
`questions.rs:833` prints the hint `fgos request result <ticket> --wait 50`.

## 2. What the caller sees while it waits

Nothing. The Rust client blocks on the socket reply; the Node child loops silently; no heartbeat, no stderr line.
After 50 s it returns `{state:"running", startedAt, argv}` and the agent must issue the call again (one more LLM
turn). The ticket itself has no progress fields:
- a `run` ticket gets its `unitRunId` only after the run ends (head-request.mjs:574-577, set in `done`), so while it
  runs the head cannot even tell which `.fgos/assignments/<unit-run>` to look at;
- a `land` ticket records no phase (queued for slot / slot held / gates / push), so a land that is queueing for the
  merge slot looks identical to one that is stuck.
In Claude Code the Bash tool shows a spinner for up to ~50 s per call, repeated 5-40 times: this is the "runs a very
long time with no visible indication" the owner sees.

## 3. Measurements

### 3a. Ticket latency (created -> settled), from the ticket files

Source: all 144 ticket files under `forgent{,-worktrees,-wt}/**/.fgos/runtime/head-tickets/` (2026-11-27 .. 2026-12-10;
tickets in removed worktrees are gone, so lead activity is under-represented).

| verb / state | n | p50 | p90 | max | total |
|---|---|---|---|---|---|
| land done | 41 | 15 s | 869 s | 1954 s | 155 min |
| land failed | 38 | 32 s | 404 s | 2466 s | 115 min |
| run done | 24 | 244 s | 821 s | 1364 s | 139 min |
| run failed | 31 | 515 s | 1316 s | 2125 s | 317 min |
| release run failed | 6 | 832 s | (2 runner-gone tickets sat "running" ~10 days) | | |

Split of land:
- path-only lands (`--paths`, portfolio/discussion files): ok n=26, median 8 s, max 727 s.
- branch lands: ok n=16, median 204 s, max 1954 s, 138 min total; `land-retries-exhausted` 2 x 41 min; `exit-1`
  4 x ~6.5 min; `land-conflict-aborted` 2 x 6.7 min; `merge-slot-busy` 11 times (30-109 s each).
- Lands with `slotHeldMs` recorded: the 2026-12-10 13:02 land took 727 s but held the slot 38 s, so ~690 s (95%) was
  queueing for the merge slot; 10:16 land 94 s total vs 29 s held. Queueing, not the land work, dominates the tail.
- Failure rate: lands 38/80 = 48% failed; runs 31/58 = 53% failed.

Why runs failed (from `.fgos/assignments/<unitRunId>/unit-summary.json`):

| outcome / reason | n | wall time lost |
|---|---|---|
| infra-exec-failed | 7 | 135 min |
| commit-failed (hook-refused 3, git-error 1) **after the worker passed** | 4 | 67 min |
| infra-no-report | 3 | 40 min |
| verdict-inconclusive | 5 | 23 min |
| blocked | 8 | 17 min |
| findings / policy-refusal | 3 | 36 min |

Infrastructure failures alone: 14 runs, ~242 min of wall time, i.e. more than all successful runs together (139 min).
Failed run tickets carry no `message` and no `stderrTail` for exit-11/13/14 (the codes say nothing); the head must dig
into the assignment to learn why.

### 3b. Poll count implied

At 50 s per call: run p50 244 s -> 5 calls; run p90 821 s -> 17 calls; max 2125 s -> 43 calls (past the 18-wait cap, so
the lead parks and a supervisor wake has to pick it up). Branch land p50 204 s -> 4-5 calls; tail 1954 s -> 40 calls.
Each call is one agent turn (model latency plus a context re-send).

Transcript check: the head sessions' transcripts were not found on this machine's readable paths (only 15 calls in 5
non-head sessions), so per-session call counts could not be measured directly.

### 3c. CLI startup cost (measured now, warm cache)

| command | wall |
|---|---|
| `fgos --version`, `fgos request result --help` (Rust host only) | 0.00 s |
| `fgos request result x` without role (host -> Node payload -> refusal) | 0.13-0.14 s |
| `FGOS_HEAD_ROLE=... fgos request result <id> --wait 0` (one real ticket read) | 0.31-0.56 s |
| `fgos request result` list (supervisor role) | 0.37 s |
| `fgos backlog show <id>` / `backlog query order` | 0.38-0.42 s |
| `fgos questions --json` | 3.74 s |

The transport overhead per call (~0.1-0.6 s, plus the socket hop and route-child spawn on the confined path) is
negligible next to the 50 s waits; `questions` at 3.7 s is the one notable cheap-read outlier (outside this scope).

## 4. Root causes

1. **The waiter waits on long, fragile work.** `request result` duration = land/run duration. Runs fail 53% of the
   time and failed runs use 70% of run wall time (317 of 456 min); 14 infra failures cost ~242 min; 4 of them threw
   away a worker that had passed (commit failed afterwards).
2. **Merge-slot queueing hidden inside land.** One measured land spent ~690 s of 727 s waiting for the slot; 11
   lands gave up `merge-slot-busy`; 2 lands spent 41 min each before `land-retries-exhausted`.
3. **Poll, not push.** No one is told when a ticket settles (lead skill says so explicitly), so heads must stay in a
   turn and spin `--wait 50` calls; the 50 s cap (under the 60 s route-child cap) forces 5-40 turns per ticket, and the
   18-wait cap converts every >15 min ticket into a park plus a supervisor-wake round trip.
4. **Zero visibility.** No heartbeat output; no `unitRunId` while running; no land phase or queue position; opaque
   failure codes (`exit-11`) with empty message. The head (and the owner watching it) cannot tell queueing from
   working from stuck.
5. Minor: dead-runner settle runs only at the start of each call, so a runner that dies mid-wait costs up to 50 s
   more; a run ticket view re-reads the assignment summary every 200 ms.

## 5. Top fixes (ranked by expected gain)

1. **Stop throwing away finished work and fail fast on infra (biggest wall-time gain).** Keep a passed worker's
   result when the commit step fails (hook-refused/git-error) and retry or hand back the commit instead of failing the
   run; detect `infra-exec-failed`/`infra-no-report` by a worker heartbeat instead of at the end; cap
   `land-retries-exhausted` far below 41 min. Gain: up to ~242 min of the 456 run-minutes in the sample (~50%), and the
   following re-run each failure triggers.
2. **Progress in the ticket and on stderr.** Have the runner write the `unitRunId` as soon as the run allocates it
   (or pre-assign it) and a `phase` field for land (`queued:N ahead` / `slot held` / `gate <name>` / `pushing`), and have
   `request result --wait` print one stderr heartbeat every ~10 s (`ticket X running 3m12s: land queued, 2 ahead`).
   Gain: removes the "hang" perception at once; lets the head decide early (e.g. abandon a land queued behind 3
   others, inspect a run's assignment while it runs). Small change (runner + readTickets loop).
3. **Push on settle instead of polling.** When `runTicket` rewrites the ticket `done`/`failed`, deliver one mailbox
   message or wake to the owning head (the supervision queue/mailbox already exist), so a head can end its turn and be
   woken; drop the "never end your turn" rule and the 18-wait park cliff. Gain: removes 5-17 polling turns per run
   (up to 40 on the tail) and the park -> supervisor-wake round trip for every ticket over 15 min.
4. **Make merge-slot queueing visible and shorter.** Report queue position and `slotHeldMs` vs queued time in the
   ticket; keep reducing non-code lands (writes-to-main rule) and batch path-only lands. Gain: in the measured case 95%
   of land time was queueing; the 30-109 s `merge-slot-busy` give-ups (11) become informed waits.
5. **Cheap: raise the per-call wait closer to the Bash tool limit** (route-child cap 60 s -> e.g. 115 s, wait cap
   50 -> 110 s, client reply timeout above it). Gain: halves poll turns (run p90 17 -> 8 calls) with a constants-only
   change; becomes moot if fix 3 lands. Also re-run the dead-runner check inside the poll loop (saves up to 50 s on a
   dead runner).

## Unresolved

- Lead tickets in removed worktrees are lost, so the sample (144 tickets) under-represents lead run/land traffic.
- Head-session transcripts were not reachable, so real poll counts per ticket were inferred, not measured.
- Exit codes 11/13/14 of `fgos run` were mapped through the assignment summary, not through the CLI exit table.
