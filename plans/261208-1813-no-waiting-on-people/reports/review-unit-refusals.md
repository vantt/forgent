# Review unit: the real refusals, their causes, the chosen delivery route (phase 6)

Row p-k264v7n6an. Read-only reproduction; nothing was started, landed or edited besides this file.

## Evidence used (and what could not be read)

- Recorded run text: the row's own notes (gemini run `unit-run-1796109737804-fcd74ebc`, 2026-12-01; claude fallback
  `unit-run-1796234917221-f29a1b5b`, 2026-12-02; claude fallback `unit-run-1796658268079-2684fc6a`, 2026-12-07) and
  the stderr quotes the supervisor copied into it and into p-ate7pcs23w.
- Event store (read-only copy `.fgos/cache/event-history.json` in the main checkout): the 2026-12-07 run left
  `session-no-result` events at 15:45:14Z for `run_unit-run-1796658268079-2684fc6a/producer/1-fb1_01`. This confirms
  the fallback settled blocked; it carries no stderr.
- Not read: the run directories' `stderr` files. They sit under the Git common dir, which this session's read hook
  blocks, and `fgos workflow records --json` / `fgos request result` did not answer on the loaded machine (timeouts;
  the latter also refuses outside a head role: `no-head-role`). So each table cell below is marked RECORDED (quoted in
  the row or its notes) or CODE (derived by reading the path cited). No live review was started.
- Code read at base `3a0c45b5e7` (the worktree carries other phases' uncommitted edits; function names are the
  stable cite).

## Refusal table (verb x executor)

The review pool settles in order gemini-class, deepseek-class, claude/sonnet fallback. Gemini and deepseek did not
refuse a verb in the 12-02 and 12-07 runs: they ended `provider-limit` (glm `lease-conflict`) before any verb ran
(cause d1). Their last run that reached the verbs is the 12-01 gemini run.

| verb | gemini-class (12-01, ran) | deepseek-class (CODE: same confined cli-spawn route) | claude fallback (12-02, 12-07) |
|---|---|---|---|
| `supervisor plans --json` | `request-socket-unavailable` (RECORDED) | same (CODE: `worker_door` -> Window -> `confined_request`, no `FGOS_HEAD_REQUEST_SOCKET`) | "This command requires approval" (RECORDED) |
| `supervisor queue --json` | `request-socket-unavailable` (RECORDED) | same (CODE) | "This command requires approval" (RECORDED) |
| `supervisor raise --kind coordination-help ...` | `request-socket-unavailable` (RECORDED) | same (CODE) | never reached; the CLI refused the verbs before it |
| `events status` | fails opening `locks/event-append.lock` on a read-only mount (RECORDED) | same (CODE: cause b) | "requires approval" (`events --help` is in the RECORDED list) |
| `events export` | same lock failure when no `--stream` is given (CODE: `export_verb` calls `status_of`); with `--stream` no lock is taken but `--out` must be writable (CODE) | same | "requires approval" |
| `workflow records --json` | answers (local read, no socket; not in any refusal list) | same | "requires approval" (RECORDED) |

Claude's refusal does not depend on the verb: stderr read "Ignoring 18 permissions.allow entries from
.claude/settings.json: this workspace has not been trusted" (RECORDED, 12-07), so the `fgos` read verbs fall through
to the interactive approval that `claude -p` cannot give.

## Causes, with the code that owns each

**(a) No request socket for a unit.** `worker_door` in `apps/fgos/src/routing.rs` maps `supervisor handled|plans|queue|raise|wake`
(and `session read|type`, `watcher tune`, `slots`, `questions list`) to `WorkerDoor::Window` for a confined caller
without a head socket. `confined_head_call` is entered from the confined branch of `apps/fgos/src/main.rs` with
`head_socket = false`; `send_confined` -> `confined_request` (`apps/fgos/src/wiring/supervision.rs`) answers
`request-socket-unavailable` ("FGOS_HEAD_REQUEST_SOCKET is not set") because only head terminal seats get a socket
(`packages/execution/engine/src/transport_round/session_attempt.rs`: "Every head gets the socket its supervisor
listens on"). A review unit is a `cli-spawn` round (`watcher.rs` `review_run_args` -> `fgos run --capability review`)
with no supervisor behind it. `plans` and `queue` are pure reads; routing them to a socket frame is what blinds a
unit, not their nature.

**(b) `event-append.lock` opened writable by read verbs.** `fgos events status` -> `diagnostics::status`
(`packages/event-store/rust/src/diagnostics.rs`, per-stream loop and `maintenance`) -> `seal::oldest_unsealed_age_sec`
(`seal.rs`) -> `locks::acquire_append` (`locks.rs`) -> holder-lock `acquire` -> `open_lock_file`
(`packages/holder-lock/rust/src/port.rs`), which opens `read+write+create`. On a read-only mount that is EACCES/EROFS
on `locks/event-append.lock`. `events export` without `--stream` takes the same path through `status_of` in
`apps/fgos/src/wiring/events.rs`. The lock's only job there is serializing a file-header age read with append
recovery and truncation (comment in `oldest_unsealed_age_sec`). The other read paths (`read`, `read_own`,
`Queue::fold`) take no append lock; the only other reader-side `acquire_append` is in `reconcile_durable_history`,
called from the seal writer. Once routed locally, `supervisor queue` reads the stream without a lock; its checkpoint
write under `.fgos/cache` can fail, which `read_checkpointed` reports as `write_error` without failing the read.
Existing harness to extend: `packages/event-store/rust/tests/read_only_state_root.rs` (same chmod 0o500 pattern; it
proves the state root only, not the lock directory).

**(c) Claude composed home has no trust entry.** The per-run home is the private config store the bwrap driver
provisions (`credentialStore.homeEnv = CLAUDE_CONFIG_DIR`). It is composed in
`packages/execution/engine/src/confinement/driver/bwrap.rs`: method `BwrapDriver::seed_private_claude_trust` -> free fn
`seed_private_claude_trust` -> `seed_claude_config_trust` in `packages/run-supervisor/rust/src/controller/trust_store.rs`.
Plan `261205-1653-stabilize-unit-runs-release-and-heads` phase 5 (`0150b67dee`, on main, 2026-12-07 09:45 +07) already
added exactly this seed, with the owning proof
`the_private_config_store_of_a_claude_launch_carries_trust_for_its_workspace_and_every_added_dir` in
`packages/execution/engine/tests/confinement_driver.rs`. The 12-07 15:44Z review run still shows the gap because it ran
on the older activated release: that plan's closing report (`reports/lead-261207-1055-closing.md`) says every claude
round of 2026-12-07 "ran on the older activated release, so they prove nothing about the fix", and its criterion 5
live half is named debt there. **Ownership: p-ate7pcs23w (plan 261205-1653 phase 5, done; live half is its named
debt).** No other plan owns it: `261208-1813-confinement-live-after-rc` covers p-dtvtgigpcf and p-mle4cta4rt (the
confinement after-table) and touches Claude config only for its own spike. So the seed is NOT widened or rewritten
here. Residual risks to verify live after activation, not to code: (1) the seed is best effort and needs the repo
root trusted in the operator's `.claude.json` and `context.cwd`/`repoRoot` in the request; (2) with trust restored,
the 18 `permissions.allow` entries (from the operator/user layer; the worktree's `.claude/settings.json` has no
`permissions` block) must cover the verbs the brief names. Phase 9's live proof checks both.

**(d) Anything else.**
1. Pool starvation: gemini/deepseek `provider-limit`, glm `lease-conflict` end before any verb (12-02, 12-07). Not a
   delivery defect; `unbindable_cause` covers "no executor can bind", not "every bound executor is limited".
2. A blocked or failed review is retried silently every tick: `HostReview::settled`
   (`apps/fgos/src/wiring/supervision.rs`) returns `Failed` for any non-`pass` outcome, `watcher::tick` clears
   `review_started`, the next tick starts a new review, and each blocked run raises its own `session-no-result`
   (3 for one run on 12-02). Nobody sees the findings, and the repeated failure is itself unreported.
3. The brief makes the unit both reader and deliverer (`core/watcher/briefs/periodic-review.md`: "raise exactly one
   event through `fgos supervisor raise`") while stating the unit "has no write grant"; that contradiction is the
   design root of (a).
4. The claim carries only `status`, `summary`, `evidenceRefs` (`packages/execution/contracts/run-result/writer.json`,
   `agentClaim`); findings have no machine form today, so any watcher-side delivery needs one.

## Cost comparison of the two delivery routes

**Route A: the watcher raises from the claim; reads run locally as read-only calls.**
- `apps/fgos/src/routing.rs`: `plans` and `queue` leave the `Window` arm of `worker_door` so a unit runs them locally
  (`raise|handled|wake` keep the window door). 1 function, about 2 lines.
- `packages/event-store/rust/src/seal.rs` (+ `diagnostics.rs` call sites): an age read that takes no append lock and
  never creates the lock file. 1 function, plus a test.
- `packages/supervision/rust/src/watcher.rs`: `ReviewSettlement::Settled` carries the findings; the tick raises them
  through the existing `ports.queue.raise` with the existing `event_id(kind, subject, ts)` before `review.done`; a
  failed raise keeps the review unsettled and retries next tick (ids dedupe). `HostReview::settled` in
  `apps/fgos/src/wiring/supervision.rs` parses them from the claim and treats `agentClaim.status == blocked` as
  undelivered. `core/watcher/briefs/periodic-review.md`: one fenced findings block replaces "raise through
  `supervisor raise`".
- New surface: one text format (a fenced JSON array in the summary). No new door, verb, persona, socket or store.
- Tests: about 5 (watcher delivery, failed raise, blocked claim, `worker_door` read routes, read-only `events status`
  and `events export`).
- Files: 6 existing source files, the brief, tests.

**Route B: a read-only table row on a unit socket.**
- A unit round (`cli-spawn`) has no supervisor and no socket. Needs a per-unit request server in the run supervisor
  (`packages/run-supervisor/rust/src/head_request.rs`, 4.7k lines, plus `controller/launch.rs`, `scope.rs`), socket
  provisioning in the confinement request and driver (`confinement/request/shape.rs`, `build.rs`, `driver/bwrap.rs`,
  `request.v1.json`, `bwrap.v1.json`), a new persona row (`reviewer`) in `head-permissions.v1.json` and
  `permissions.rs` with a persona field in the envelope (`envelope.v3.json`), the unit-run host wiring
  (`apps/fgos/src/wiring/unit_run_host/`), and the lock fix (b) anyway, because `events status` is not a socket verb.
- New surface: a unit-scoped socket and persona; every unit then holds a head-class capability (the trust boundary
  widens).
- Tests: more than 10 across run-supervisor, session-host, execution engine and fgos; a live round to prove it.
- It still needs (b) and (c); route B removes neither.

## Chosen route: A (the watcher raises from the claim)

Measurement did not overturn the default. B touches about three times the files, adds a trust boundary and a persona
(RUL104: better, not bigger; plan Non-goals: no new door or persona), and solves only (a). A reuses the keeper's raise
port and `event_id` dedupe and keeps the unit write-less, as its brief already declares. Reverse path: the change is
in-tree; no state, activation or remote is touched before land.

## Widen list for phase 7

Phase 7's footprint (plan.md) already covers `packages/supervision/rust/src/watcher.rs`,
`packages/supervision/rust/tests/watcher.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/routing.rs`,
`core/watcher/briefs/periodic-review.md`, `packages/event-store/rust/src/layout.rs`,
`packages/event-store/rust/tests/**`, `docs/platform/supervision/spec.md`, `docs/platform/event-store/spec.md`.
Beyond it, phase 7 needs a widen for:

| path | why |
|---|---|
| `packages/event-store/rust/src/seal.rs` | `oldest_unsealed_age_sec` takes the append lock (cause b); the lock-free age read lives here |
| `packages/event-store/rust/src/diagnostics.rs` | `status` and `maintenance` call it; switch to the lock-free read |
| `apps/fgos/src/wiring/events.rs` | only if `export_verb` (no `--stream`) needs its own read-only status call instead of `status_of`; otherwise untouched (decide after the seal.rs change) |

The wiring proof that a confined unit's `supervisor plans` and `queue` run locally with no socket goes into
`apps/fgos/tests/supervision_verbs.rs`, which is already in the plan footprint; no extra test file is needed.

Not widened, by decision: `packages/execution/engine/src/confinement/driver/bwrap.rs` and
`packages/run-supervisor/rust/src/controller/trust_store.rs` (cause c is owned by p-ate7pcs23w; its live proof waits for
the activated rc), `packages/holder-lock/**` (the writable open is right for writers; the read verb must stop calling
it), `packages/session-host/**` (route B only).

Remaining after phase 7 and not this plan's: the claude trust live proof (c) and pool starvation (d1). A review that
settles blocked still raises its own `session-no-result`; route A closes only the delivered-finding case of d2.
