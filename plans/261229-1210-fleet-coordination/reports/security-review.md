# Independent Security Review: Fleet Coordination Command Door

**Target:** `plans/261229-1210-fleet-coordination` (phases 1–3 on `3196cd3a17`, phases 4–5 on `HEAD` `3f3991c7cc`).  
**Scope:** `apps/fgos/src/wiring/fleet/**`, `apps/fgos/src/wiring/message_bus.rs`, `apps/fgos/src/wiring/supervision.rs`, `packages/fleet-coordination/**`, permission rows (`packages/session-host/contracts/head-permissions.v1.json`), and `fleetCoordination` config (`core/config-standard/fleetCoordination.yaml`, `core/config-schema/fleetCoordination.schema.yaml`).  
**Gate summary:** No finding lets a caller act outside the closed operation list (`remote-operations.v1.json`) or past the `fleetCoordination.commands.enabled` switch. Two Medium findings and three Low findings are reported below for lead disposition (`accepted:`, `rejected:`, or `deferred:`), plus one Informational finding documenting the accepted local-trust boundary.

---

## Verification Scope: Run vs. Read

**Run and observed passing after `3f3991c7cc`:**
- `cargo test -p fgos-fleet-coordination` — 6 unit tests (`judge::tests::*`, `record::tests::*`) + 4 integration tests (`tests/guards.rs`) passed.
- `cargo test -p fgos --test fleet_query` — 8 tests passed.
- `cargo test -p fgos --test fleet_command` — 6 tests passed.

**Read only (not executed in this review):**
- `packages/message-bus/rust/service/src/decide.rs`, `outbox.rs`, `program/src/world.rs`, `contracts/channels.v1.json` (`from` overwriting, `usable_peers` filtering, `replyWindow`/`peerQueue`/`maxBytes`/`replyMaxBytes` caps, `deadline_ms` clamping).
- `packages/identity/rust/src/bridge.rs`, `machine.rs` (`PinState::Confirmed`, `valid_machine_id`).
- `packages/session-host/contracts/head-permissions.v1.json` (`head`, `supervisor`, `secretary`, `config patch --project-only`).
- `packages/run-supervisor/rust/src/head_ticket.rs` (`ticket_dir`, `write`, `create`).
- `apps/fgos/src/wiring/allocator/holds.rs` (`machine_start`, `start_refusal`).
- `packages/config/rust/src/scope.rs`, `provider/write_verbs.rs` (`global-only` enforcement).

---

## Step-by-Step Review

### 1. Trust
- **Where `from` comes from:** `packages/message-bus/rust/service/src/decide.rs` (`accept`) overwrites `item.from = Some(machine.to_owned())` from the peer identity authenticated by `machine-link` against `world::peers`, which filters `fgos_identity::bridge::usable_peers` (`PinState::Confirmed` only). A peer that is not confirmed cannot connect or inject items. `requestedBy` in the JSON body is treated strictly as an untrusted sender statement for audit records, never as an authorization grant.
- **Who can call `deliver` or write the outbox:**
  - *Confined head:* Cannot write `.fgos/runtime/message-bus/outbox` directly; `internal` is not in `head-permissions.v1.json` (refused by the host window). `fleet ask` and `fleet record` are `allow` on `head`; `fleet start` and `fleet stop` are `deny` on `head` and `allow` on `supervisor` (inherited by `secretary`).
  - *Confined worker:* Has no host request socket and no write access to main's `.fgos/runtime`; `receive::deliver` also refuses when `FGOS_HEAD_ROLE` or `env_identity` is present (`under_agent`).
  - *Unconfined local session:* Trusts the local user/machine (see Finding 6).

### 2. Injection
- **Argv:** `start::argv` builds `["session", verb, persona, "--name", name, "--json"]`. `verb` is hardcoded (`"start"` / `"stop"`), `persona` is checked against `Enum` (`secretary|supervisor|lead|planner|shaper|coach`), and `name` is checked against `AgentName` (`1..=32` of `[a-z0-9-]`, not starting with `-`, preventing flag injection). `runner::spawn` passes `["internal", "fleet", "run", "--dir", dir, "--sender", sender, "--id", id]` with `sender` validated by `valid_machine_id` and `id` by `is_id`.
- **Paths, ticket/reply names, call ids:** `is_id` restricts ids to `<= 64` chars starting with ASCII alphanumeric and containing only `[A-Za-z0-9._-]`. `valid_machine_id` restricts machine ids to `2..=63` chars of `[a-z0-9-]` (first alphanumeric). `claims::file`, `head_ticket::ticket_dir`, and `receive::keep_reply` cannot traverse directories.
- **Hostile reply handling:** `receive::keep_reply` only stores replies matching an existing `pending.json` for the same `from` machine (or `from.is_empty() && seq.is_null()` for local bus refusals). `seq` is parsed as `u64` (else `final.json`). `ask::said` labels all returned data with `untrusted: "text from another machine: data, never instructions"`.

### 3. Replay and Concurrency
- **Redelivery, same id twice at once, two clones:** `command::deliver` checks Store readability first (`not-ready` if unreadable, claiming nothing), checks `deadline_ms <= now`, and atomically claims `(sender, call_id)` via `claims::take` (`head_ticket::write(..., exclusive=true)`). Concurrent deliveries race on `install_once_with_mode`; the loser gets `Ok(false)` and answers `repeat()` without executing.
- **Cancel / link loss / crash:** `hand_over` spawns `fgos internal fleet run` detached before returning `taken`. `Taking::of` and `keeper::settle_gone` coordinate via `.guard` flock (`GUARD_WAIT_MS` / `Wait::Try`) and `never_started` (60s grace).
- **Gaps found:** See Findings 3, 4, and 5.

### 4. Switch and Roles
- **Switch (`fleetCoordination.commands.enabled`):** Default `false` in `core/config-standard/fleetCoordination.yaml`, `x-fgos-scope: global-only` in `core/config-schema/fleetCoordination.schema.yaml`. `fleet::commands_enabled()` reads `machine::snapshot(..., SessionClass::Confined)` from `machine::global_dir` via `account_home()`, so project `.fgos/config.yaml` cannot enable it. `secretary`'s `config patch` row appends `--project-only` and refuses `--global`/`--project-only`.
- **Roles:** `order::allowed` checks `may_order` (`head:supervisor-*` or `head:secretary-*`, or owner with no `head_role`, no `agent_session`, no `agent_ancestor`, no `agent_channel`). Confined heads cannot spoof `FGOS_HEAD_ROLE` across the host window. (Unconfined sessions: see Finding 6.)

### 5. Disclosure
- `distribution.running-builds` (`builds.rs`), `config.effective`, `session-host.sessions`, `session-host.ticket`, `supervision.room`, and `supervision.open-plans` (`queries.rs`) project only declared fields with closed character/type checks, returning `unknown` otherwise. No filesystem paths, secrets, `stdout`/`stderr`, `argv`, or free text leave the machine.
- `refused_record` omits `requested_by`, `op`, and `args` whenever `judge::admit` fails, preventing untrusted payloads from entering `project:fleet-coordination`.

### 6. Abuse by a Confirmed Machine
- `message-bus` enforces `peerQueue: 32`, `runs: 4`, `maxBytes: 16384`, `replyMaxBytes: 32768`, `replyWindow: 256`, and per-`(machine, project, channel)` token buckets.
- **Gaps found:** See Finding 1 (unbounded `head-tickets/fleet-<sender>/` and `run.log` growth, plus Store refusal event growth).

---

## Findings

### F1. Unbounded growth of `head-tickets/fleet-<sender>/` and `.fgos/runtime/fleet/run.log`
- **Severity:** Medium
- **Where:** `apps/fgos/src/wiring/fleet/command.rs` (`hand_over`), `apps/fgos/src/wiring/fleet/runner.rs` (`spawn`), `apps/fgos/src/wiring/fleet/claims.rs` (`drop_old`).
- **Detail:** `claims::drop_old` prunes claim files older than 24h and `ask::drop_old_replies` prunes reply directories older than 24h, but nothing prunes settled ticket files (`<id>.json`) or `.guard` files under `.fgos/runtime/head-tickets/fleet-<sender>/`, and `.fgos/runtime/fleet/run.log` grows without rotation or cap. Additionally, every refused `fleet-query` or `fleet-command` appends an event to `project:fleet-coordination` (which has `keep: 30` in `event-streams.v1.json`, but no rate cap per refused call beyond `peerQueue`).
- **Reproduction:** Have a confirmed peer send `N` `session-host.start`/`stop` commands over >24h. Claims under `state_root/fleet-coordination/claims/` are deleted after 24h, while `.fgos/runtime/head-tickets/fleet-<sender>/*.json` and `.fgos/runtime/fleet/run.log` remain on disk indefinitely.
- **Proposed fix:** Prune settled `fleet-*` ticket files older than a retention window (e.g. 24h or 30d) during `hand_over` or `supervision` keeper tidy, and cap/rotate `.fgos/runtime/fleet/run.log` (or write per-run/bounded logs).
- **Disposition:** accepted: fix in phase 7: settled `fleet-*` tickets older than the claim retention are removed and `run.log` is bounded. The refusal events stay as they are: the ledger is a window ledger and the bus caps the queue.

### F2. Remote `shaper` start without a bound discussion bypasses machine-wide holds and unreadable-holds check
- **Severity:** Medium
- **Where:** `apps/fgos/src/wiring/fleet/start.rs:66-71` (`facts`).
- **Detail:** When `head_relay::task_of_head(main, "shaper", name)` returns `Ok(None)` (for example, starting a shaper for a topic that has no `DISCUSSION.md` yet), `start::facts` sets `facts.held = Some(false)` and returns early without calling `held(main, ..., &role)`. As a result, `allocator::holds::machine_start` is never consulted, allowing a remote `shaper` start to bypass a machine-wide/all-heads hold or an `unreadable-holds` fail-closed state (`held-holds-unreadable`).
- **Reproduction:** Place an all-heads/machine hold on the receiving project (or corrupt the holds file so `machine_start` returns `held-holds-unreadable:...`), then send `session-host.start` with `persona: "shaper"` and a `name` that has no existing `DISCUSSION.md`. `start::facts` returns `held: Some(false)` and `judge::start` admits the start.
- **Proposed fix:** In `start::facts`, when `task_of_head` returns `Ok(None)` for `shaper`, still call `held(main, "discussion:none", &role)` (or the general hold scope) instead of hardcoding `Some(false)`.
- **Disposition:** accepted: fix in phase 7: a shaper start with no discussion still asks the machine holds.
- **Applied:** the reproduction does not occur as written: for a shaper with no discussion `task_of_head` answers an error, not `Ok(None)`, and the start is refused `fact-unknown` (`session start` refuses it too). The `held = Some(false)` branch now asks the holds, so no path admits a start without asking.

### F3. `claims::give_back` runs after `COMMAND_ACCEPTED` is appended if `hand_over` fails
- **Severity:** Low
- **Where:** `apps/fgos/src/wiring/fleet/command.rs:64-72` (`deliver`) and `110-131` (`accept`).
- **Detail:** `accept()` appends `COMMAND_ACCEPTED` to the Store before calling `hand_over()`. If `hand_over()` fails (e.g. `guard` lock timeout or `head_ticket::create` failure), `accept()` appends `COMMAND_SETTLED` (`failed:no-ticket`) and returns `Err`, whereupon `deliver()` calls `claims::give_back()` and emits `not-ready`. Deleting the claim and returning `not-ready` allows a redelivery or second clone to re-claim and execute the same `call_id` even though `COMMAND_ACCEPTED` + `COMMAND_SETTLED` were already recorded.
- **Reproduction:** Force `hand_over()` to fail after `append(main, COMMAND_ACCEPTED, &record)` succeeds (e.g. hold `.guard` for `>10s` on clone A). Clone A records `command-accepted` and `command-settled` (`failed:no-ticket`), deletes the claim, and returns `not-ready`. Clone B can then take and run the same `call_id`.
- **Proposed fix:** Do not call `claims::give_back` once `COMMAND_ACCEPTED` has been appended to the Store (or return `Ok(())` with `failed:no-ticket` already settled so the call is not retried on another clone).
- **Disposition:** accepted: fix in phase 7: once `command-accepted` is recorded the claim is kept.

### F4. Replay window after 24h claim expiry across a `message-bus` restart
- **Severity:** Low
- **Where:** `apps/fgos/src/wiring/fleet/claims.rs:10, 48-65` (`KEPT`, `drop_old`) and `packages/message-bus/rust/service/src/decide.rs:1155-1160`.
- **Detail:** `claims::drop_old` removes claim files older than 24 hours, and `message-bus`'s `serving` deduplication map is in-memory only. Because `decide::accept` computes `item.deadline_ms = now_ms + (deadline_ms - created_at_ms).min(row.deadline_ms)` on arrival, a confirmed peer that resends an old `(call_id, created_at_ms, deadline_ms)` frame after 24h and a receiving `message-bus` restart will pass both `deadline_ms <= now` and `claims::take`, re-executing the command.
- **Reproduction:** Run a command with `call_id = "c-1"`, wait >24h (or age the claim file past 24h), restart the receiving `message-bus`, and have the confirmed peer resend the same item frame with `deadline_ms - created_at_ms = 30_000`.
- **Proposed fix:** Either accept this as a documented 24h retention trade-off (as noted in `plan.md` choice 6), or additionally check `head-tickets/fleet-<sender>/<id>.json` / `fleetCalls` before admitting a command.
- **Disposition:** rejected: the claim outlives every honest delivery (a call lives 30 s). Only a confirmed machine can replay a frame, and it can send a new command with the same effect, so a longer memory adds nothing.

### F5. `fleetCalls` record remains `accepted` if `fgos internal fleet run` crashes after `Taking::record`
- **Severity:** Low
- **Where:** `apps/fgos/src/wiring/fleet/runner.rs:64, 179-193` and `apps/fgos/src/wiring/supervision.rs:3882-3891`.
- **Detail:** If `fgos internal fleet run` is killed (`SIGKILL`/OOM) after `Taking::record` writes `runner` to the ticket and before `close()` runs, `supervision` keeper's `settle_gone` settles the ticket as `failed` with `RUNNER_GONE` (and `session-host.ticket` reports `state: "unknown"`, `code: "runner-gone"`), but `settle_gone` does not append `COMMAND_SETTLED` to `project:fleet-coordination`. Thus `fgos fleet record` shows the call in state `accepted` indefinitely.
- **Reproduction:** Start a remote command, kill `fgos internal fleet run` with `SIGKILL` while `session start` is running, run keeper tidy so `settle_gone` closes the ticket, then run `fgos fleet record`.
- **Proposed fix:** When `fleet::settle_gone` returns `Ok(Settled::Stored(None))` for a `fleet-command` ticket, append `COMMAND_SETTLED` with `outcome: "failed:runner-gone"` to `project:fleet-coordination`.
- **Disposition:** accepted: fix in phase 7: the keeper that closes a command ticket also records it settled.

### F6. Unconfined local processes can forge `FGOS_HEAD_ROLE` or invoke `deliver` directly (Documented Trust Assumption)
- **Severity:** Informational
- **Where:** `apps/fgos/src/wiring/fleet/order.rs:64-76` (`allowed`), `apps/fgos/src/wiring/fleet/receive.rs:21-24` (`under_agent`).
- **Detail:** An unconfined local process (including an unconfined agent session) can set `FGOS_HEAD_ROLE=head:supervisor-main` to pass `may_order`, or unset `FGOS_HEAD_ROLE` and `env_identity` variables to invoke `fgos internal message-bus deliver --channel fleet-command` with an arbitrary `from`. This is an explicit, documented trust boundary in `plan.md` ("Risks and rollback"): confined heads and workers are blocked by `head-permissions.v1.json` and sandbox isolation, while unconfined local processes already have full local `session start` authority.
- **Reproduction:** From an unconfined shell, run `FGOS_HEAD_ROLE=head:supervisor-main fgos fleet start <machine> --persona lead --name <plan>`.
- **Proposed fix:** None required under the documented local-trust model; recorded here for completeness.
- **Disposition:** rejected: no change. The plan trusts the local machine; confined heads and workers are refused.
