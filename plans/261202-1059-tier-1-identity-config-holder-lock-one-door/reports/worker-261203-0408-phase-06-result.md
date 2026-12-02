# Phase 6 result: door rows and the secrets spec line

Status: DONE_WITH_CONCERNS. The edits are made; `node --test test/architecture.test.mjs` could not be run here (see Verify).

## What changed per step

### 1. One owner per `retiredBy` (seven rows)

Owner naming follows the form the model already uses for plan phases: `261124-1026-harden-next-round#T<n>`. The plan is a draft, so it is live. Its phase T7 is "Work, last (program step S7)" and removes the `legacy-node` payload. Its phase T9 owns the frozen mailbox measurement modules (the same owner `process-control-signal.yaml` already names).

| Row | Owner now named in `retiredBy` | Why that owner |
|---|---|---|
| `agent-hook-table` | `261124-1026-harden-next-round#T9` | the remaining exceptions are harness scripts that move or go with the frozen mailbox measurement modules |
| `derive-executor-facts` | `261124-1026-harden-next-round#T7` | the twins and the session-head capacity overlay all go with the Node payload |
| `process-facts-proc` | `261124-1026-harden-next-round#T9` | the debt entry `scripts/lib/mailbox-live-confined.mjs` is a frozen mailbox measurement module |
| `node-callers-reach-execution-only-through-its-seam-...` | `261124-1026-harden-next-round#T7` | every importer is a Node facade or twin; the session-host tail of `261122-0118` is done (status: done), so the closed plan is only mentioned as history, not as owner |
| `global-fgos-directory` | `261124-1026-harden-next-round#T7` | the Node facade and `llm-accounts`; the `state_root.rs` debt stays with `p-n22bigucgp` (another phase of this plan retires it) |
| `event-store-maintain-policy` | `261124-1026-harden-next-round#T7` | the Node adapter retires with the Node payload |
| `packaging-doctor-judgments` | none (no debt, no `retiredBy`; unchanged) | the row has no `retiredBy` today |

"The mailbox lane" and "S7" were not owners (no plan, phase or `p-` id), so they were replaced.

### 2. Specific door patterns

- `event-store-maintain-policy.yaml`: removed the `names: [sync_due]` list and the pattern `fn sync_due`. The new pattern is the full signature `pub fn sync_due(timers: &Timers, last_attempt: Option<(u64, &str)>, now_sec: f64) -> bool`. Counts: `lifecycle.rs` 5 to 2, `node-addon/src/event_store.rs` 2 to 1, `maintenance.mjs` stays 1. The `apps/fgos/src/invocation_doors.rs` entry was dropped, because it only matched through the old name (`outcome.sync_due`), so it would be reported stale. That caller read is no longer counted.
- `packaging-doctor-judgments.yaml`: `version_row`, `launcher_row` and `curl_row` left the shared `fn (...)` pattern and the `names` list. Each now has its own full-signature pattern (`fn version_row() -> RowOutcome`, `fn launcher_row(env: &[(String, String)]) -> RowOutcome`, `fn curl_row(env: &[(String, String)]) -> RowOutcome`). Count for `apps/fgos/src/wiring/doctor/packaging.rs` 28 to 25. I computed it by hand from the file (3 signatures, 7 other definitions, 15 call-site names outside `#[cfg(test)]`).

### 3. Secrets spec "Implementation" line

`docs/platform/secrets/spec.md` now says: partly built; crate `fgos-secrets` at `packages/secrets/rust/` (about 670 lines of source, 560 of tests, plus the declaration schema); consumer is the dependency in `packages/execution/engine/Cargo.toml`. "Design status" is untouched (still "Draft proposal. Not signed.").

Facts found while checking, recorded in the line: no `.rs` file under `packages/` or `apps/` outside the crate's own tests uses `fgos_secrets`, so the engine declares the dependency but does not call it yet. There is no `fgos secrets` route in `command-routes.json` and no secrets row in `doctor-registry.v1.json`.

### 4. Note for the planner of `plans/261124-1026-harden-next-round`

Its phase 0 step 0 ("door-row owners", the twelve `retiredBy` lines) is met here for the seven rows above, which now name `261124-1026-harden-next-round#T7` or `#T9`. The planner should confirm those two phases accept the rows. The rest of the twelve are not touched here (outside this phase's write scope).

## Verify

- `node --test test/architecture.test.mjs`: **not run to a result.** It needs a Rust host binary (`FGOS_HOST_BIN` or an activation manifest). Plain `node --test` fails at `loadModel` with `host-unavailable`. I built `target/debug/fgos` (`cargo build -p fgos`, passed), but the sandbox refused the command that sets `FGOS_HOST_BIN`, so the door check was never executed. The counts above are hand-computed from the checker's counting rules (pattern spans count; name spans inside a pattern span drop; test ranges blanked). The lead should run: `FGOS_HOST_BIN=$PWD/target/debug/fgos node --test test/architecture.test.mjs`. The `NAMED_DOOR_DEBT` guard should hold: `derive-executor-facts`, `global-fgos-directory` and `process-facts-proc` still have debt and still have a `retiredBy`.
- `grep -h '^retiredBy' packages/component-authority/model/doors/*.yaml`: ran. The seven rows in scope start with one owner. Not met for the whole model: about 25 other rows still start with `S7`, `S6b`, or a `backlog row`. They sit outside this phase's write scope (acceptance criterion 8 reads over all rows), so criterion 8 is not fully met by this phase alone. The planner of `261124-1026` or a follow-up phase needs to take them (suggest: `261124-1026-harden-next-round#T7` for the `S7` rows, `#T6` for `S6b`).

## Questions the brief asks to record

None asked. No module-calls-Git question is in this phase.

Concerns/Blockers: the architecture test was not executed (see Verify); the criterion 8 grep is only partly true across the model.

## Fix round

Owner chosen per row (one owner at the start, a colon, then prose):
- list-run-directories: `p-uojivokdqy:`
- execution-s-node-seam: `261124-1026-harden-next-round#T6-T7:` (closed plan 261122-0118 dropped as owner)
- the-node-bind-facade-has-only-its-named-callers: `261124-1026-harden-next-round#T6-T7:`
- resolve-invocation-root: `261124-1026-harden-next-round#T7:`

Check: the retiredBy grep over doors/*.yaml, filtered by the owner pattern, printed nothing.

## Fix round 2

Quoted the invalid plain scalars so the door model loads under YAML 1.2: list-run-directories retiredBy (double-quoted); event-store-maintain-policy sync_due pattern and packaging-doctor-judgments version_row, launcher_row, curl_row patterns (single-quoted). packaging-doctor-judgments reason now says the named functions are pinned by their full signature (event-store-maintain-policy reason had no by-name wording, left as is). execution-s-node-seam and the-node-bind-facade retiredBy now start with 261124-1026-harden-next-round#T7 and name T6 in the prose. docs/platform/secrets/spec.md: "only partly built".

Verification: owner grep prints nothing; `node scripts/run-tests.mjs test/architecture.test.mjs` 102 pass, 0 fail (the model loads). A separate python yaml parse was blocked by the sandbox and not run.
