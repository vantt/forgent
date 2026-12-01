# Diagnosis: lost head request sockets, and the secretary's silent ticks

Plan 261129-0719-stop-wake-never-fire, phase 7 (acceptance criteria 10 and 11, both `[debt-ok]`).
Rows p-tep6reiuef and p-dgs2lsfudr (tick half). Report only, no code changed.

**Evidence status.** The owner's OS evidence (kernel log, `$XDG_RUNTIME_DIR/fgos` listing, secretary transcripts) was
not available when this was written. Everything below is what code alone proves, plus the dated evidence already
recorded in `plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md`. Each missing read is named in
"Missing evidence" with what it would settle.

## 1. Socket loss: what the code proves

### 1.1 How a request socket is named and served

- The request socket path is `terminal_socket_path("<attemptId>-req")`: `<runtime dir>/<first 16 hex of sha256>.sock`
  (`packages/run-supervisor/rust/src/controller/launch.rs:179-183`;
  `packages/execution/engine/src/transport_round/session_attempt.rs:274-281`). The attempt's own GO socket uses the same
  scheme, so both match the sweep's name filter (`controller/runtime_dir.rs:139-145`).
- The supervisor binds it beside the GO socket (`supervise/terminal.rs:799-813`, `bind_beside` at `:240-249`).
- It is served only from the supervisor's `tick()`: `server.poll(listener)` accepts and spawns a thread per connection
  (`supervise/terminal.rs:615-619`; `head_request.rs:458-475`). Nothing else accepts on that listener.
- It is unlinked when the attempt ends (`AttemptSocket::close`, `terminal.rs:285-295` with its `Drop`) and in `tick()`
  when the gate is gone (`terminal.rs:612-613`).

### 1.2 Can the orphan sweep unlink a live request socket?

The sweep runs on every `fgos run` (`packages/execution/engine/src/unit_run/run.rs:271` calling
`machine_reads.rs:11-27`) and removes a `<16hex>.sock` that is a socket, owned by this uid, and whose absolute path is
not in the set returned by `bound_unix_socket_paths` (`runtime_dir.rs:173-196`).

- The set is read from `/proc/net/unix`, fields 8 onward joined by spaces (`packages/process/rust/src/platform/linux.rs:583-595`).
  The listing happens before the table is read, so a socket bound between the two is not in the listing
  (`runtime_dir.rs:159-168`). That ordering race is closed.
- **Proven by code: yes, in one situation.** `/proc/net/unix` lists only the sockets of the reading process's network
  namespace (proc(5), `/proc/net/unix`: the table is per network namespace). If the process running the sweep is in a
  different network namespace from the supervisor that bound the socket, a live socket is absent from the table and the
  sweep unlinks it. Nothing in `remove_orphan_attempt_sockets` checks the
  namespace, the supervisor's liveness, or whether the table is plausibly empty; `Some(empty set)` removes every
  attempt socket in the directory.
- Whether any `fgos run` ever runs in another network namespace is **not proven**. The only `--unshare-net` in the tree
  is a doctor probe of a broken network (`packages/execution/engine/src/confinement/cleanup/probes/basic.rs:284`). The
  driver adds only `--unshare-pid` (`confinement/driver/bwrap.rs:876`), but `--unshare-all` (which includes the network
  namespace) is recognised in a supplied bwrap argv (`confinement/request/attestation.rs:68,91`; sample in
  `packages/execution/contracts/confinement-request/authority.v1.json:1386-1399`). So a namespace split would need a
  caller-supplied `--unshare-all`; none was found in a launch path, and none is ruled out for a hand-supplied argv.
  A head's own `fgos run` sees the same namespace as the supervisor unless a confinement adds one.
- Path-print difference: the table prints the path as bound, and the sweep builds `dir.join(name)` from
  `resolve_runtime_socket_dir` (`runtime_dir.rs:63-68`) and compares by exact string equality (`runtime_dir.rs:183`),
  with the table read through the one door `bound_unix_socket_paths` (`packages/process/rust/src/facts.rs:381-384`).
  A *different* `XDG_RUNTIME_DIR` makes the sweep list another directory, so it removes nothing there (it never sees the
  supervisor's files). Only two spellings of the *same* directory (for example a symlinked value) make a live socket's
  bound path differ from the sweep's `dir.join(name)`, and then the sweep unlinks it. Whether such a pair exists in
  practice is open.
- Not removed: a socket owned by another uid, a non-socket, a directory (`runtime_dir.rs:181-183`).

### 1.3 Can a stuck supervisor stop serving its socket without unlinking it?

**Proven by code: yes.** The listener is polled only inside `Sup::tick()` (`terminal.rs:615-619`). The socket file stays
until the attempt ends. Any blocking call earlier in the same `tick()` or in its caller stalls service while the path
and the kernel-bound socket remain:

- `core.read(key, None, Some("visible"))` is called from `tick()` (`terminal.rs:633`) on the screen-sample cadence and
  is a call into the terminal backend; its timeout, if any, is not bounded in this file.
- `carrier_check` (`terminal.rs:621`, defined `:686`) is also a backend call.
- The callers: `send()` runs one `tick()` at its start (`terminal.rs:740`) and then `pane.send_typed` (`:744`) and the
  other `drive()` steps with no polling in between, so a long typed brief or a slow step starves the listener for its
  whole length. Only `pause()` (`:780-786`) and the end-of-attempt wait (`:945-947`) loop `tick()` with `sleep(TICK)`.
  A stall in any step skips `poll`.

Effect on a client (`packages/run-supervisor/rust/src/head_client.rs:160-191`): a missing file and a file left by a
killed supervisor both fail at `metadata`/`connect` with `request-socket-unavailable`; a bound socket that is not
accepted gives `reply-timeout` once the connection is queued; the read/write timeouts are set only after `connect`
(`:179-180`), so a full listen backlog makes `connect` itself hang the client. Consequence:
`request-socket-unavailable` cannot tell the sweep's unlink from an OOM kill (both leave no live listener), so the
symptom alone proves neither. A second way to stop serving without unlinking: `poll` closes new connections when
`MAX_CONNECTIONS` (8) are busy (`head_request.rs:57,460-463`), which the client sees as `reply-timeout`. Whether a stall
of either kind ever happened is open; no log in the repo records one.

### 1.4 Chain from OOM

The ds-rig5dsai5l record states kernel OOM kills on 2026-11-26 at 17:00-17:03, 18:18 and 19:14-19:37 that killed the
watcher service, mailbox-sync, `systemd --user` and the run supervisors of several heads at once, after which only two
heads kept a request socket, and `head:supervisor-forgent`, a shaper and the 2313 lead showed
`request-socket-unavailable` with no event raised
(`plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md:84-85`). A killed supervisor cannot run
`Drop`, so its sockets stay as files until the next sweep removes them (this is exactly what the sweep exists for,
`runtime_dir.rs:147-151`). The mechanism that made one kill take many was a shared systemd unit with `OOMPolicy=stop`
(same file, lines 95 and 111); the fix is that discussion's, not this report's.

## 2. The ds-que32ftgg6 shaper, 2026-11-26 evening

The loss is recorded in `plans/backlog/p-tep6reiuef-*.md` (line 3 title, line 12: shaper pane w6:p2CH said its session lost
its request socket on 2026-11-26) and in `ds-aozqmqwk5h` R3
(`plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md:107`: OOM proven for the watcher cgroup, the shaper
"falls in that window but is not tied to it by evidence"). The backlog row also says the secretary's own stop of that
head ended `stop-not-ended` twice; that predates the dead-supervisor branch of 2026-11-28 (`eb42f7ca6c`), so it
describes the stop path before that fix and says nothing more about the cause of the socket loss.

Time and symptom match the OOM window in 1.4 (the evening kills, supervisors dead, no event raised). Code shows no
other path in that window that unlinks a request socket (sweep only unlinks sockets not in the bound table, and a dead
supervisor's socket is by definition unbound), but as 1.3 shows, `request-socket-unavailable` cannot separate the sweep
from an OOM kill. So code alone makes OOM the likely cause, but **does not prove it for this shaper**: that needs the
kernel log lines naming the supervise PID (see Missing evidence 1). Any other socket loss outside the OOM window is
unexplained until evidence 1 and 2 arrive.

## 3. Secretary: silent tick generations

What the skill text defines (`core/skills/fgos-secretary/SKILL.md:28-36`):

- The tick is a session cron armed on every start by `/loop 15m run the fgos-secretary Start ritual tick`. The text itself
  says it "lives only in that session, so it is re-armed on every start" (`:30-32`). Consequence proven by the text: a
  session that rotates, restarts or loses its harness scheduler without re-running the Start ritual has no tick, and
  nothing else in the skill re-arms it or detects its absence.
- A tick with nothing new "ends at once with no message" (`:35-36`). A silent generation is therefore the expected output
  of an idle tick; silence alone does not show the loop died. Only the absence of any tick-time effect (queue read,
  mailbox read) distinguishes a dead loop from an idle one, and the skill emits no per-tick record for an idle tick.
- `fgos.coordination.question-relayed` is recorded only when questions are relayed (`:138-143`), "each time you relay open
  questions". An idle tick writes nothing, so missing relay records are the consequence of both a dead loop and an idle
  loop. They also go missing when the secretary relays in a message without running the `fgos metrics record` command (a
  step the model must remember; nothing enforces it).
- 'New' means "not yet relayed in this session" (`:36-37`): a successor re-relays open questions once, so a rotation
  produces relay records from the new session id, not the old one.

Causes the code and text can **rule out**: none. A bug in the tick's relay cap or ordering is not provable from the text,
and no code owns the tick (it is prose read by the agent), so nothing here excludes rotation, a crash, an idle tick or a
skipped record step; the section-5 bullet on the session-local, unrecorded tick (`SKILL.md:28-37, 138-143`) is why the
text cannot tell them apart.

Not provable here: whether the generations went silent from rotation dropping the `/loop`, a crash, or idle ticks. That
needs the transcripts (Missing evidence 3).

## 4. Missing evidence and what it would settle

| # | Evidence | Settles |
|---|----------|---------|
| 1 | Kernel log (`journalctl -k` / `dmesg`) for 2026-11-26 17:00-19:37, lines naming the `fgos` supervise PIDs | whether the ds-que32ftgg6 shaper's supervise was OOM-killed (cause proven) or lost its socket otherwise |
| 2 | `ls -l $XDG_RUNTIME_DIR/fgos` plus `/proc/net/unix` on a machine where a head just lost its socket, with `echo $XDG_RUNTIME_DIR` as seen by the head's `fgos run` and by its supervisor, and the client's error (`request-socket-unavailable` alone cannot tell the sweep from an OOM kill; `reply-timeout` means a bound, unserved socket) | whether the sweep ever removes a live socket (an existing path absent from the table, a network-namespace split, or two spellings of one directory) |
| 3 | Secretary session transcripts around the silent hours: whether `/loop` fired, was re-armed after rotation, or fired with nothing to relay | which of rotation, crash or idle explains the gaps; whether relay records were skipped |
| 4 | Any log of a supervise process stalled in `tick()` (a stack dump of a head whose socket path exists but refuses service) | whether a stuck tick ever occurred |

## 5. Conclusions

**Proven by code**
- A live request socket is served only from `tick()`; a stalled tick leaves the path in place and unserved
  (`terminal.rs:615-619`).
- The sweep decides "orphan" by exact path equality against `/proc/net/unix` of its own network namespace, with no
  liveness or namespace check; an empty or foreign table removes everything it can match (`runtime_dir.rs:168-196`,
  `linux.rs:583-595`).
- A killed supervisor leaves its socket file behind and cannot unlink it (`Drop` does not run); the sweep exists for that.
- The secretary tick is session-local, not re-armed except by the Start ritual, and writes no record for an idle tick
  (`SKILL.md:28-37, 138-143`).

**Ruled out by code**
- The listing/table ordering race in the sweep (`runtime_dir.rs:159-168`).
- The sweep removing another user's socket, a regular file or a directory (`runtime_dir.rs:181-183`).

**Open**
- Whether OOM, the sweep, or a stuck tick caused the ds-que32ftgg6 shaper's loss (OOM is the best fit by time, unproven for
  that PID): needs evidence 1, 2, 4.
- Whether any sweeper runs in a different network namespace, or sees the socket directory through a different spelling,
  than the supervisor: needs evidence 2.
- Why tick generations went silent and why relay records are missing: needs evidence 3.

## 6. Follow-up rows (open through the secretary; none is opened by this report)

1. **Orphan sweep must not unlink a socket whose supervisor lives.**
   Done when: `remove_orphan_attempt_sockets` refuses to remove anything when the bound table is empty or lacks every
   known live supervisor's socket, or confirms the socket's owner is dead by process identity instead of by table
   membership alone; one proof in `packages/run-supervisor/rust/tests/controller_runtime_dir.rs` (an unreadable-namespace
   table removes nothing). Open this row only if evidence 2 shows a live socket removed.
2. **A stalled supervisor tick must be visible, not silent.**
   Done when: a supervise `tick()` that has not completed within a stated bound raises an event, or the request listener
   is served from its own thread so a blocked backend call cannot starve it; one owning proof. Open only if evidence 4
   shows a stall.
3. **Secretary tick liveness must be observable.**
   Done when: each tick (including an idle one) leaves one cheap record the supervisor can read, and a missing tick for
   a stated period is reported; or the Start ritual is shown to re-arm after rotation by a test or transcript check. Open
   only if evidence 3 shows the loop was dropped.
4. **Relay record is enforced rather than remembered.**
   Done when: relaying questions to the owner and recording `question-relayed` are one door, so a relay cannot occur
   without its record. Open only if evidence 3 shows relays without records.

## 7. Named debt for the plan's closing report

Criteria 10 and 11 are met only as far as code proves (sections 1, 3, 5). Sections 2, 4 and the open items in 5 are
named debt until the owner supplies evidence 1-4.
