# Phase 4 — gate environment and seat holder

## What ran
- `cargo test -p fgos-run-supervisor` — every test binary green; `--test head_request` 113 passed, 0 failed (112 before the new committed-`.fgos` test).
- `cargo fmt` on `fgos-run-supervisor` and `fgos-git`.
- Note: `only_the_head_request_handover_…` failed once only because the `internal_harness` example binary was not built in the shared target (`install: cannot stat`); `cargo build -p fgos-run-supervisor --example internal_harness` fixed it. Environmental, not a code fault.

## Changes
- `head_request.rs`: `scrub_agent_env` (ENV_ORDER, `fgos_identity::launcher::SCRUBBED`, login-home names read from `worker-env-allowlist.v1.json`, plus CLAUDE_PROJECT_DIR / FGOS_HEAD_REQUEST_SOCKET / FGOS_CONFINED / claim-at) applied to the gate child and to `run_verb`; the gate child additionally drops every `HERDR_*` variable (herdr session variables made `dispatch_explain_…` red). Prefix `HERDR_` is the one the attempt-intent contract already names; no second list.
- Gate seat: waiting and refusal messages name each holder (`seat k: role, ticket id, since time`); the waiting state is on the running ticket and in the supervisor log.
- Tests: `a_gate_child_and_head_request_host_scrub_calling_session_agent_variables` (now with HERDR_ENV, HERDR_SOCKET_PATH on the gate child), `waiting_or_refused_gate_seat_names_the_holders_role_ticket_and_since_when`, `a_gate_check_sees_the_tips_committed_fgos_bytes_in_a_checkout_the_worktree_door_stripped`.
- `docs/platform/run-supervisor/spec.md` section on the gate pool: holder naming and scrubbed environment.

## Design decision: sidecar vs existing records
The seat (`lanes.rs`, `<lockRoot>/gate/<k>.lock`) is a kernel flock with no content. `holder-lock` can describe the holding process (pid tuple, origin, cmdline) but carries no role or ticket. The head-ticket JSON has role, id, startedAt and runner pid, but lives under each holder's own project `.fgos/runtime/head-tickets/`; a waiter that shares only the machine lock root (the gate is machine-scope) cannot find it. So no existing record can name the holder for a waiter in another project; the `<k>.holder.json` sidecar stays (written after the seat is held, removed on drop, unreadable files ignored).

## Step 1 (stripped checkout)
Both gate doors (`release run`, `release check`) run every argv only in `make_check_checkout`, which already calls `materialize_committed_state` after `fgos worktree create`. No other gate path in scope runs commands in a stripped checkout. Added the missing proof (third test above). Other `worktree create` callers (execution, distribution) are outside scope and were not audited.
