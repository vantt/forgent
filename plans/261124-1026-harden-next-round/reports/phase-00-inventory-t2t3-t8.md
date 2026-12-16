# Inventory: layer T2-T3 session and layer T8 supervision (Node -> Rust)

Input to phase 0 (2026-12-14), written by a read-only inventory agent on `74d843425c`. `run-one <file>` is the one-file test door defined in `phase-00-recount.md`. The decisions that settle its open questions are in `phase-00-recount.md` §6; where they differ, §6 wins.

Worktree `261124-1026-harden-next-round` at `74d843425c`. Read-only. Line counts are `wc -l`; importer data is
`the importer graph (phase-00-recount.md, method)`, spot-checked with `rg`/`git grep`.

## 0. Findings that change the plan text

1. **A fourth Rust->Node bridge that the program goal does not name.** `fgos internal head-request --run-dir` (Rust,
   `packages/run-supervisor/rust/src/head_request.rs:5174-5190`) hands every head-socket "policy" verb to Node via
   `exec_payload("head-request", .., ENTRY, ..)`, where `ENTRY = "src/session-host/head-request.mjs"`
   (`head_request.rs:45`, `attempt_step.rs:80`). So `session start|rotate|answered|restore role|stop`, `land`, `run`,
   `worktree create`, `request result`, `questions ask|ack|cancel|answer`, `metrics record`, `supervisor done|widen`
   sent by a confined head all still run in Node. The rotation executor is a second Node exec:
   `head-request.mjs:1159` spawns `node <payloadRoot>/src/session-host/head-start.mjs --request <file>`. Also the Rust
   supervisor spawns `<host> session start|stop|rotate` (`apps/fgos/src/wiring/supervision.rs:1269,1436,1880`), which is
   a legacy-cli route, so supervision itself depends on Node for every head lifecycle step. Add `head_request.rs` ENTRY
   + `exec_payload` to the list of bridges to delete; T2-T3 owns it.
2. **Debt `p-rypvkc3kai` (herdr shim) is already done.** `fgos backlog show p-rypvkc3kai` answers `status: done`;
   landed `423e133532` (plan `261202-1059` phase 5, closing report `lead-261203-0822-closing.md:61`). Door row
   `installation-shim-location.yaml` `retiredBy` now says "no herdr or other Rust debt is left". Phase 1's input line
   "Debt `p-rypvkc3kai` (herdr shim, D23)" is stale; nothing to do but strike it.
3. **C5 is already fixed** (see (b)). Phase 2's input "§3 C5 (the stale T8 tier name in `layers.yaml`)" is stale.
4. **`packages/portfolio/*.mjs` is gone** (last commits `deac0c4bff`, `aacb2c4473`); phase 2's text still names it.
5. **The terminal-control Node facade is dead in production.** `src/terminal-control/client.mjs` has one prod importer,
   `src/runner/dispatch/terminal-slot.mjs`, whose only importer `src/runner/dispatch/worker-session-boot.mjs` has no
   prod importer (graph: `prod: []`), only `scripts/record-mailbox-hook-fixtures.mjs:1191-1198` (frozen fixture
   recorder) and tests. Rust twins exist: `packages/run-supervisor/rust/src/terminal_slot.rs`,
   `packages/terminal-control/rust/src/route.rs`, `apps/fgos/src/wiring/doctor/terminal.rs` (grace rule at :216).

## 1. File table

| path | lines | job | live? (callers) | existing Rust owner of the same job | verdict | tests importing |
|---|---|---|---|---|---|---|
| src/session-host/head-request.mjs | 1175 | head-socket policy verbs (route child), ticket runner, `request result`, rotation request half (`requestRotation`, `markSuccessorAnswered`, `startRotation`) | **Rust bridge** (`head_request.rs:45` exec), bin `session start/rotate/list`, `request result` (bin:3250,3262,3316), rotate.mjs | ticket write/settle already in `run-supervisor/rust/src/head_request.rs` (`write_ticket` :4345, `settle_dead_tickets` :3747, release tickets), `ticket_progress.rs`; forwarder `session-host/rust/src/forwarder.rs`; questions verbs are Rust (`apps/fgos/src/wiring/questions.rs`) | port -> `packages/run-supervisor/rust/src/head_request.rs` (relay verbs, tickets) + `apps/fgos/src/wiring/head_session/` (start/stop/rotate policy); delete `ENTRY`/`exec_payload` | 4: head-request (1487), head-rotation (1030), head-stop (347), head-list (143) |
| src/session-host/head-start.mjs | 1073 | place/start a head (`placeHead`, `startHeadSession`), wake decision, placement record, rotation executor (`rotateHeadSession`, `checkRequest`, `resolveOrphan`) | bin `session stop` (assertHeadArgs), head-request, head-list, head-stop, rotate.mjs; **exec'd by path** as rotation executor (`head-request.mjs:1159`) | launch: `apps/fgos/src/wiring/unit_run_host/session_attempt.rs` (engine `launch_session_attempt`); grants `session-host/rust/src/permissions.rs`; head name `supervision/rust/src/portfolio.rs:1179 head_name`; placement readers `wiring/supervision.rs:1788`, `observe_sources/head_state.rs`, `doctor/session_host.rs` | port -> `apps/fgos/src/wiring/head_session/{start,rotate}.rs` (composition) + pure rules in `packages/session-host/rust/src/` | 8: head-start (936), head-rotation, head-request, head-stop, head-list, head-permission-mode, head-name-labels, architecture |
| src/session-host/head-stop.mjs | 238 | stop/sleep a head, end-dead-attempt | bin `session stop` (bin:3269), head-request `stopVerb` | `execution` op end-dead-attempt (Rust, via execution-door); supervisor retire in `wiring/supervision.rs` | port -> `apps/fgos/src/wiring/head_session/stop.rs` | 1: head-stop |
| src/session-host/head-plan.mjs | 349 | plan/discussion/backlog a lead or planner head belongs to; head-name resolution; footprint at trunk tip | head-start, head-request | `supervision/rust/src/portfolio.rs` (`head_name`, plan reading, vocabulary), `wiring/supervision.rs` (footprint) | port (mostly reuse) -> `packages/supervision/rust/src/portfolio.rs` (`plan_of_head`) | 4: head-plan (224), head-request, head-rotation, head-name-labels (61) |
| src/session-host/head-list.mjs | 65 | read-only join Identity sessions x placements | head-request (`listHeadSessions`) <- bin `session list` | `observe_sources/head_state.rs` (same join for `fgos.head.state`) | port -> `apps/fgos/src/wiring/head_session/list.rs` reusing head_state reader | 1: head-list |
| src/session-host/head-grants.mjs | 65 | thin port over the addon's permission table (`grantOf`, `headPersonas`) | head-start, head-request, head-request-client | `session-host/rust/src/permissions.rs` (the table, compiled in) | delete (twin) | 5: head-grants (38), head-permission-mode (66), head-request, head-start, `test/live/head-grant-probe.live.mjs` |
| src/session-host/head-request-client.mjs | 198 | Node frame client of the head socket (`session write/save/start/rotate`, restore-role) | bin `session write|save` (bin:3225,3242), head-request, head-start | `run-supervisor/rust/src/head_client.rs` (425 lines, same frames; :87 names the JS twin) | delete (twin); confined frames built in `apps/fgos/src/routing.rs` via head_client | 1: head-request |
| src/session-host/client.mjs | 224 | thin client of `fgos internal session-host` | head-start, head-stop | `session-host/rust/src/host.rs`, `route.rs` | delete (facade) | 2: client (55), group-queue (88) |
| src/session-host/start-context.mjs | 56 | thin client of `fgos internal start-context compose` | head-start, **src/setup/instruction-projections.mjs** (T9), scripts/project-agents.mjs | `apps/fgos/src/wiring/start_context.rs` | delete with last caller (T9 owns the setup caller) | 1 (`test/docs/run-doors-doctrine.test.mjs`) |
| src/session-rotation/rotate.mjs | 209 | rotation rules: reasons, stop-facts/measure checks, lock, incidents, stop trace, executor verdict | bin (`ROTATION_REASONS`), head-request, head-start, head-stop | `session-host/rust/src/rotation/{decide,measure,handoff,last_message}.rs` (read side, decision) | port -> `packages/session-host/rust/src/rotation/` (request/executor write side) | 4: rotate (69), head-rotation, head-stop, handoff-store |
| src/session-rotation/handoff-store.mjs | 141 | write handoff files + `latest.json`, redaction | head-request, head-start, head-stop, rotate | reader `session-host/rust/src/rotation/handoff.rs` (writer missing) | port -> `packages/session-host/rust/src/rotation/handoff.rs` (add writer) | 2: handoff-store (161), head-stop |
| src/terminal-control/client.mjs | 178 | Node facade of `fgos internal terminal-control` + allocation scan | only dead chain (terminal-slot <- worker-session-boot, no prod), fixture script | `terminal-control/rust/src/route.rs`, `core.rs`; `run-supervisor/rust/src/terminal_slot.rs` | delete (dead facade) | 1: client-route (171) |
| src/terminal-control/config.mjs | 106 | `terminal.*` merge + 2 rules | only client.mjs | `apps/fgos/src/wiring/doctor/terminal.rs` (grace rule), `packages/config/rust/src/validate.rs`, `execution.rs:586` (retain) | delete (dead twin) | 1: setup/terminal-config (51) |
| src/git/main-checkout-delete-guard.mjs | 614 | shell lexer + verdict "mass delete inside main checkout" + zsh trap check | scripts/main-checkout-delete-guard-hook.mjs (spawned by bin `handleHook`, bin:3482-3495) | none for the verdict; `git/rust/src/driver.rs:2104 main_checkout_root` is the twin of its `checkoutOf` (disk-only, no subprocess); prefilter data in `distribution/rust/src/agent_hooks.rs` | port -> `packages/git/rust/src/delete_guard.rs` (verdict) + `apps/fgos/src/wiring/delete_guard_hook.rs` (payload/protocol); authority to settle in council (D12) | 1: git/main-checkout-delete-guard (332) |
| scripts/main-checkout-delete-guard-hook.mjs | 79 | reads each CLI's payload, answers in its protocol | bin `hook main-checkout-delete-guard` | `wiring/mailbox_hook.rs`, `questions_hook.rs` show the native hook pattern | delete (moves into wiring/delete_guard_hook.rs) | 1: scripts/main-checkout-delete-guard-hook (46) |
| src/runner/main-checkout-activity.mjs | 122 | commit-activity beacon read/judge/write/clear | `.githooks/pre-commit:32` (writer+judge), bin `clearBeaconIfOwn` in `cleanup` (1198,1215), `compound` (1613), `return` (3031,3061) | reader `holder-lock/rust/src/status.rs:777 parse_beacon`, `:801 beacon_status` | port -> `packages/holder-lock/rust/src/beacon.rs` (split from status.rs) + one op on the existing `fgos internal` lock route (`holder-lock/rust/src/route.rs:250`) | 5: runner/main-checkout-activity (72), e2e/main-checkout-activity-beacon (111), cli/fgos-return, cli/fgos-post-merge, architecture; also runner/land-vs-manual-commit, e2e/main-checkout-lock-hook |
| src/runner/main-checkout-reset-guard.mjs | 159 | `main-checkout-reset` use case: refusal text, SafeRestore under main-checkout lock | bin `main-checkout-reset` (bin:3383) | `git/rust/src/restore.rs` (SafeRestore, `reset --hard` at :906), holder-lock main-checkout lock, `fgos git recover` (native) prints this verb | port -> `apps/fgos/src/wiring/main_checkout_reset.rs` over `fgos_git` restore | 2: runner/main-checkout-reset-guard (105), architecture |
| src/portfolio/plan-sections.mjs | 82 | plan section/criteria/Unattended-run reader | only scripts/plan-contract-check.mjs:21 | `supervision/rust/src/portfolio.rs` reads frontmatter only, not sections | move-to-script (inline into the script) | 0 direct (via test/scripts/plan-contract-check.test.mjs, 882) |
| scripts/plan-contract-check.mjs | 816 | repo's plan contract check | land gate `.fgos/config.yaml:328`, `.githooks/pre-commit:737`, planner opening golden | `portfolio_verdict` / `resource-check` (overlap, cycles) already Rust; contract rules are Node only | keep as repo script (T8); see hard spot H5 | 1: test/scripts/plan-contract-check (882) |

Totals in scope: Node prod `src/` 5,133 lines (+79 script) to remove; Node tests about 6,100 lines tied to them.

## 2. Routes and Node-served subcommands / hook kinds

| route | Node handler files | verdict | evidence (callers) |
|---|---|---|---|
| `session start` | bin:3260-3305 -> head-request `startHead` -> head-start `startHeadSession`; confined: head-request-client frame -> Rust socket -> Node route child | port -> `apps/fgos/src/wiring/head_session/start.rs`; confined frame built in `routing.rs` via `head_client.rs` | 30 files incl. skills; `wiring/supervision.rs:1269` spawns it |
| `session stop` | bin:3266-3283 -> head-stop | port -> `head_session/stop.rs` | 4 files (fgos-secretary, fgos-supervisor skills); `supervision.rs:1436`; worker door `routing.rs:798` |
| `session rotate` | bin -> head-request `rotateHead`/`requestRotation` -> spawns head-start executor | port -> `packages/session-host/rust/src/rotation/` + wiring; executor becomes a host child (`fgos internal session-rotate --request`) | 4 files (handoff skill, session-host spec); `supervision.rs:1880`; native `hook session-rotation` sends it through the socket |
| `session list` | bin:3249 -> head-request -> head-list | port -> `head_session/list.rs` (reuse `observe_sources/head_state.rs` join) | fgos-supervisor skill, session-host spec |
| `session write`, `session save` | bin:3220-3247 -> head-request-client (frame only; Rust answers the frame) | port: build frame in `routing.rs` (`OTHER_CLIENT_DOORS`, routing.rs:1584-1596 lists them as "Node payload" frames) via `head_client.rs`; delete Node client | 9 + 3 files (lead, shaping, secretary skills) |
| `session read`, `session type` | native already | none | - |
| `request result` (route `request`, legacy-cli) | bin:3310-3332 -> head-request `requestResult` (ticket reader) | port -> native route over run-supervisor ticket reader | 12 files (lead agent, opening goldens) |
| socket-only verbs `session answered`, `session restore role`, `land`, `run`, `worktree create`, `metrics record`, `supervisor done|widen`, `questions ask|ack|cancel|answer` | head-request `runHeadRequest` (:956-1043) | port into `head_request.rs` (relays = forwarder + Rust tickets; questions verbs call Rust questions directly, no host hop) | contract `packages/run-supervisor/contracts/head-request.v1.json` |
| `hook main-checkout-delete-guard` | bin `handleHook` :3459-3495 + script + verdict | port -> native kind (`delete_guard_hook.rs`); add to `native` list in command-registry and route table | 2 doc files; hook rows rendered by `agent_hooks.rs:752,818,877,2130`; doctor rows `*-hook-wired` probe it |
| `hook decision-question` | bin `handleHook` -> `src/runner/hook.mjs` -> `src/state/decision-question.mjs` | **not this phase**: phase 5 T7 (N3), bound by Q1's answer | `routing.rs:1270`, `apps/fgos/tests/mailbox_routes.rs:278` |
| `main-checkout-reset` | bin:3383-3392 -> main-checkout-reset-guard | port -> `wiring/main_checkout_reset.rs` | 15 doc files (`coding-worktree-safety.md`, how-tos); `fgos git recover` prints it |

Not in scope (noted): `handoff`, `handoff-return` are Work handoff verbs (T7), not session rotation.

## 3. Door rows and doctor rows

| row | today | what this phase must do |
|---|---|---|
| `delete-guard-keyword-list` | allowed `agent_hooks.rs`(3); `retiredBy ...#T2-T3`; reason names the Node test matcher `test/git/main-checkout-delete-guard.test.mjs:11-12` | keep row (prefilter data stays a lasting door); when the Node test goes, rewrite `reason` (the Rust guard test reads `delete-guard-prefilter.v1.json` and is inside or outside the walk: if inside, add it to `allowed`), drop `retiredBy` |
| `main-checkout-activity-beacon` | allowed `src/runner/main-checkout-activity.mjs`, `holder-lock/rust/src/status.rs`, `command-registry.mjs` | replace the Node entry by `packages/holder-lock/rust/src/beacon.rs`; status.rs reads through beacon.rs (count may drop to 0 there); keep `command-registry.mjs` (description text) until T9; drop `retiredBy`; update `packages/holder-lock/contracts/main-checkout-activity.v1.json` writer field |
| `execution-s-node-seam` (owner T7) | allowed `head-start.mjs`(2), `head-request.mjs`(1), `head-stop.mjs`(2), all "S7" | T2-T3 deletes those three files, so it must remove these three entries in the same change (stale `allowed` counts break the door walk). The row's `retiredBy` (T7) is untouched. |
| `no-node-from-native-packaging` (T9) | reason says the hook route is "a legacy-cli route until the hook verdicts are native" | text-only update after the delete-guard slice (still legacy for `decision-question` until T7) |
| `installation-shim-location` | herdr debt already gone (`423e133532`) | nothing |
| doctor rows | all rows touching this scope are `rust:*` (`session-rotation-orphans` rust:session-host, `terminal-control`, `terminal-allocations`, `*-hook-wired` rust:packaging, `main-checkout-hook-wired` rust:git); none is `bridge:S6b|S7` | no doctor body to port. `*-hook-wired` rows keep probing the shim's `hook` route (now native for the guard) |

Model rows to edit: `components.yaml` `session-host` (drop `src/session-host/` path and the 4 `exceptions` for head-*.mjs
once deleted), `session-rotation` (drop `src/session-rotation/`; add `packages/session-host/rust/src/rotation/` or fold
the component into session-host: council), `terminal-control` (drop `src/terminal-control/`), `supervision` (drop
`src/portfolio/`), runner row exception for `src/runner/main-checkout-activity.mjs` (components.yaml:1114).

## 4. Implementation slices

Order: A, B, C, D are independent (disjoint footprints, one wave), except the shared generated files
(`packages/host-runtime/contracts/command-routes.json`, `command-manifest.json`, `src/cli/command-registry.mjs`,
`bin/fgos.mjs`, `test/node-files-baseline.txt`, `test/suite-baseline.json`, `packages/git/contracts/mutation-census.v1.json`):
A, C and E all touch the route table and bin. Either serialize A -> C -> E1 -> E2/E3 on those files, or give one
integration step the generated files (regenerate once). Below each slice names them.

### A. Delete guard native (needs Q1 = (a); see (a) below)
- depends-on: none (Q1 answered).
- footprint: `packages/git/rust/src/delete_guard.rs` (new module, existing crate), `packages/git/rust/src/lib.rs`,
  `packages/git/rust/tests/delete_guard.rs`, `packages/git/contracts/delete-guard-vectors.v1.json` (new: the cases of
  today's Node test, recorded from it before deletion), `apps/fgos/src/wiring/delete_guard_hook.rs` (new),
  `apps/fgos/src/wiring/mod.rs`, the host hook dispatcher (where `mailbox`/`questions` hook kinds are dispatched),
  `src/cli/command-registry.mjs` (`native` list of `hook` += `main-checkout-delete-guard`), regenerated
  `command-routes.json`/`command-manifest.json`, `bin/fgos.mjs` (drop `DELETE_GUARD_HOOK_KIND` branch :3459-3495
  partly), `packages/component-authority/model/doors/{delete-guard-keyword-list,no-node-from-native-packaging}.yaml`,
  `test/node-files-baseline.txt`, `test/suite-baseline.json`, `packages/git/contracts/mutation-census.v1.json`.
- Node deleted: `src/git/main-checkout-delete-guard.mjs` (614), `scripts/main-checkout-delete-guard-hook.mjs` (79).
- Routes retired: `hook main-checkout-delete-guard` Node path.
- Node tests retired: `test/git/main-checkout-delete-guard.test.mjs` (332) -> owned by `packages/git/rust/tests/delete_guard.rs`
  over the vector file (refusal cases, prefilter coverage over `delete-guard-prefilter.v1.json`, zsh traps);
  `test/scripts/main-checkout-delete-guard-hook.test.mjs` (46) -> one wiring proof in `apps/fgos/tests/` (Claude exit 2
  + stderr, agy JSON deny, fail-open on bad payload, Codex argv unwrap). `test/setup/agent-hooks.test.mjs` names the kind
  only as text (check).
- Rust reuse: `driver::main_checkout_root` replaces `checkoutOf`/`isMainCheckoutRoot` (note: Node also requires a
  `.fgos` dir at the root; keep that rule).
- Proof: `cargo test -p fgos-git delete_guard`, `cargo test -p fgos --test delete_guard_hook`,
  `cargo test -p fgos-distribution agent_hooks`, `run-one test/rust-host/command-routes.test.mjs`,
  `run-one test/architecture.test.mjs`.
- Size: Node -693, Rust +~900 (lexer ~500 Node lines -> ~650 Rust, verdict + payload), tests -378 Node / +~450 Rust.
- Rollback: revert the commit; no state outside the tree. The release must be restaged/activated for agents to get
  the native kind (hook rows call the shim, unchanged).

### B. Commit beacon and commit gate in holder-lock
- depends-on: none.
- footprint: `packages/holder-lock/rust/src/beacon.rs` (new, split of `status.rs:765-830`), `status.rs`,
  `packages/holder-lock/rust/src/route.rs` (one op on the existing `fgos internal lock-fd` route, e.g. `beacon judge-write
  --writer <id> --window-ms` and `beacon clear-own --writer`; no new verb), `packages/holder-lock/contracts/main-checkout-activity.v1.json`,
  `packages/holder-lock/contracts/internal-route.*.v1.json`, `.githooks/pre-commit` (lines 32, 847-884 call the route),
  `bin/fgos.mjs` (5 `clearBeaconIfOwn` sites -> call the route through `src/holder-lock/driver.mjs runLockRouteSync`, the
  existing Node lock door, until T7 moves those verbs), door row `main-checkout-activity-beacon.yaml`, components.yaml:1114.
- Node deleted: `src/runner/main-checkout-activity.mjs` (122).
- Node tests retired: `test/runner/main-checkout-activity.test.mjs` (72) -> `packages/holder-lock/rust/tests/beacon.rs`
  (judge: same writer passes, other writer in window refuses, corrupt fails open, write atomic; vectors already in the
  contract file, `status.rs:1576`). `test/e2e/main-checkout-activity-beacon.test.mjs` (111) stays as the one e2e wiring
  proof (pre-commit -> route), edited to drop the Node import. Edit `test/cli/fgos-return.test.mjs`,
  `fgos-post-merge.test.mjs`, `land-vs-manual-commit.test.mjs`, `architecture.test.mjs` imports (read the beacon file
  directly or through the host).
- Proof: `cargo test -p fgos-holder-lock beacon status`, `cargo test -p fgos --test internal_lock_routes`, the 4-5 Node
  files above through run-one.
- Size: Node -122 (+~10 in bin/pre-commit), Rust +~180, tests -72/+~120.
- Rollback: revert; beacon file format unchanged (v1, `{v,kind,writer,writtenAt,windowMs,auditPid}`), so old and new
  writers interoperate. Pre-commit needs the activated host to carry the new op: stage/activate before landing the
  pre-commit change (or the hook refuses, fail-closed).

### C. `main-checkout-reset` native
- depends-on: none (serialize with A on route table/bin).
- footprint: `apps/fgos/src/wiring/main_checkout_reset.rs` (new), `apps/fgos/src/wiring/mod.rs`, host verb dispatch,
  `src/cli/command-registry.mjs` (route_kind native), regenerated route/manifest, `bin/fgos.mjs` (drop case :3383-3392 and
  import :80), `apps/fgos/tests/main_checkout_reset.rs` (new).
- Node deleted: `src/runner/main-checkout-reset-guard.mjs` (159).
- Node tests retired: `test/runner/main-checkout-reset-guard.test.mjs` (105) -> Rust unit tests of the refusal rule
  (dirty / lost commits / confirm) + one CLI wiring test; `packages/git/rust/tests/safe_restore.rs` already owns SafeRestore.
  `test/architecture.test.mjs` entry removed.
- Proof: `cargo test -p fgos main_checkout_reset`, `cargo test -p fgos-git --test safe_restore`, run-one on
  `test/rust-host/command-routes.test.mjs`, `test/cli/fgos-lock-fence.test.mjs`, `fgos-claim*.test.mjs` (they name the verb).
- Size: Node -170, Rust +~250, tests -105/+~180.
- Rollback: revert; SafeRestore WAL format is the Rust crate's own (unchanged).

### D. Dead terminal-control facade
- depends-on: none.
- footprint: `src/terminal-control/` (delete), `src/runner/dispatch/terminal-slot.mjs`, `src/runner/dispatch/worker-session-boot.mjs`
  (dead, owned by the runner/dispatch component: coordinate, see H3), `scripts/record-mailbox-hook-fixtures.mjs:1185-1215`
  (pane mode: call `fgos internal terminal-control` directly or remove the mode), components.yaml `terminal-control`
  paths, door rows that list `record-mailbox-hook-fixtures.mjs`/`worker-session-boot` if any count changes.
- Node deleted: client.mjs 178, config.mjs 106 (+ terminal-slot 104, worker-session-boot 225).
- Node tests retired: `test/terminal-control/client-route.test.mjs` (171): the route behaviours are owned by
  `packages/terminal-control/rust/tests/{core_rules,core_failures,herdr_driver_fake}.rs`; `test/setup/terminal-config.test.mjs`
  (51): grace/retain owned by `apps/fgos/src/wiring/doctor/terminal.rs` tests and `packages/config/rust/src/validate.rs`;
  the 3+2 tests of worker-session-boot/terminal-slot -> `packages/run-supervisor/rust/src/terminal_slot.rs` tests.
- Proof: `cargo test -p fgos-terminal-control`, `run-one test/architecture.test.mjs`.
- Size: Node -613 (with the two dispatch files), tests about -400, Rust 0.
- Rollback: revert; no state.

### E1. Head-socket relay verbs native (shrinks the Node route child)
- depends-on: none (serialize with A/C on route table).
- footprint: `packages/run-supervisor/rust/src/head_request.rs` (answer `land`, `run`, `worktree create`, `metrics record`,
  `supervisor done|widen`, `request result`, `questions *` itself: forwarder + its own `write_ticket`; a detached ticket
  runner becomes a host child `fgos internal head-ticket --ticket <file>` instead of `node head-request.mjs --ticket`),
  `packages/run-supervisor/rust/src/route.rs`, `packages/run-supervisor/contracts/head-request.v1.json`, native route for
  `request result` (command-registry + generated files, bin case :3310-3332 deleted), `src/session-host/head-request.mjs`
  (delete lines ~226-930 and the relay cases).
- Node deleted: about 700 lines of head-request.mjs.
- Node tests retired: the relay/ticket cases of `test/session-host/head-request.test.mjs` (most of its 1,487 lines) ->
  `packages/run-supervisor/rust/tests/` (ticket lifecycle, lead footprint refusal, secretary run argv, request result
  wait) and `apps/fgos/tests/questions_head.rs` (already owns the questions relay end to end).
- Proof: `cargo test -p fgos-run-supervisor head_request`, `cargo test -p fgos --test questions_head`,
  run-one `test/session-host/head-request.test.mjs` (remaining cases).
- Size: Node -700, Rust +~600, tests -~900/+~500.
- Rollback: revert. State: ticket files under the head's ticket dir must stay byte-compatible (`head-request.v1.json`
  ticket shape, `.progress` sidecar via `ticket_progress.rs`); a ticket written by Node before the land is read by Rust.

### E2. Head start/stop/list native (one branch with E3; land together)
- depends-on: E1.
- footprint: `apps/fgos/src/wiring/head_session/{mod,start,stop,list}.rs` (new), `packages/session-host/rust/src/`
  (placement record writer `placement.rs`; grant read from `permissions.rs`), `packages/supervision/rust/src/portfolio.rs`
  (`plan_of_head`, discussion/backlog task of a head, reuse `head_name`), `apps/fgos/src/routing.rs` (`session write|save|start`
  confined frames through `head_client.rs`; remove them from `OTHER_CLIENT_DOORS`), command-registry/generated files,
  `bin/fgos.mjs` (drop the `session` case), `packages/component-authority/model/doors/execution-s-node-seam.yaml` (3 entries),
  components.yaml `session-host`, `.claude/agents/{secretary,supervisor}.md`, `core/agents/{secretary,supervisor}.yaml`,
  `core/skills/fgos-{secretary,supervisor}/SKILL.md` (+ `.agents/` copies, regenerated goldens under
  `packages/agent-start-context/goldens/`): they name "GRANTS in `src/session-host/head-grants.mjs`"; retarget to
  `packages/session-host/contracts/head-permissions.v1.json`.
- Node deleted: head-start start half (~660), head-stop 238, head-list 65, head-plan 349, head-grants 65, client 224,
  head-request-client 198 (start-context.mjs stays until T9 moves `src/setup/instruction-projections.mjs`).
- Node tests retired: head-start (936), head-stop (347), head-list (143), head-plan (224), head-grants (38),
  head-permission-mode (66), head-name-labels (61), client (55), group-queue (88) -> Rust: `apps/fgos/tests/head_session.rs`
  (start: already/role-held refusal, planner claim ticket, lead worktree ensure, wake decision; stop: sleep facts,
  dead-supervisor end; list: join), `packages/supervision/rust/tests/portfolio.rs` (head name, plan-of-head ambiguity),
  `packages/session-host/rust/tests/permissions.rs` (grants; already owns the table).
- Size: Node -~1,800, Rust +~1,300, tests -~1,950/+~1,000.

### E3. Rotation native (same branch as E2)
- depends-on: E2 (same branch; no interim shim).
- footprint: `packages/session-host/rust/src/rotation/{request,executor}.rs` (new), `rotation/handoff.rs` (add the
  writer), `apps/fgos/src/wiring/head_session/rotate.rs`, `packages/run-supervisor/rust/src/head_request.rs` (answer
  `session rotate|answered|restore role|start|stop` natively; delete `ENTRY` and the `exec_payload` call), `attempt_step.rs`
  (drop `exec_payload` if no other user), `packages/session-host/contracts/rotation-files.v1.json` (writer names),
  `packages/holder-lock/contracts/lock-registry.v1.json` (lock `session-rotation` owner), `apps/fgos/src/wiring/session_rotation_hook.rs`
  (only if it names Node).
- Node deleted: head-start rotation half (~410), head-request rest (~475), rotate 209, handoff-store 141. After E3:
  `src/session-host/` holds only start-context.mjs; `src/session-rotation/` empty.
- Node tests retired: head-rotation (1,030), rotate (69), handoff-store (161), rest of head-request -> Rust:
  `packages/session-host/rust/tests/rotation.rs` (request checks, below-threshold, in-progress, answered mismatch,
  orphan resolve, handoff write/redact/latest pointer), `apps/fgos/tests/head_session.rs` (executor end to end with a fake
  session host).
- Proof (E2+E3): `cargo test -p fgos-session-host`, `cargo test -p fgos-run-supervisor`, `cargo test -p fgos-supervision`,
  `cargo test -p fgos --test head_session --test questions_head --test session_write_publish --test sleeping_lead_worktree`,
  run-one `test/architecture.test.mjs`, `test/rust-host/command-routes.test.mjs`; live smoke on this machine:
  `fgos session start shaper --name <x>`, `fgos session rotate ... --reason manual`, `fgos session stop`.
- Size (E3): Node -~1,235, Rust +~900, tests -~1,350/+~600.
- Rollback (E2+E3): revert the land. State outside the tree: lineage folders `.fgos/runtime/session-rotation/<persona>-<name>/`
  (`placement.json`, `latest.json`, handoff `.md`, `rotation.json`, `request-*.json`, `answered.json`, `stop-trace.jsonl`,
  `rotation.log`) must stay byte-compatible both ways, so a revert keeps live heads readable; a rotation in flight across
  the activation switch is the risk (stop rotations or land in a quiet window). Release activation: heads started by the
  old release exec the old payload's executor (it is resolved from `activeReleaseEntry`), so restage/activate before
  relying on the native path.

### F (T8). Supervision Node remainder
- depends-on: none.
- footprint: `scripts/plan-contract-check.mjs` (inline the 82 lines of `src/portfolio/plan-sections.mjs`),
  `src/portfolio/` (delete), components.yaml `supervision` paths, `test/node-files-baseline.txt`.
- Node deleted: 82. Tests: `test/scripts/plan-contract-check.test.mjs` unchanged (owns the behaviour).
- Proof: run-one `test/scripts/plan-contract-check.test.mjs`, `cargo test -p fgos-supervision --test portfolio_verdict`.
- Size: src -82, scripts +~75. Rollback: revert.
- C5: nothing to do (already fixed).

## 5. Hard spots and questions

- **H1 (Q1 for the owner, phase 1 step 3).** See (a). It binds slice A and phase 5's decision-question hook.
- **H2 Delete-guard authority.** The verdict is a shell lexer plus a main-checkout rule. Proposed owner: `git` (main
  checkout identity is `git`'s, `driver::main_checkout_root` is the twin); the git row's `owns` does not name it, so the
  council (D12) adds "main-checkout mass-delete verdict" to `git.owns` or picks another crate. No new crate.
- **H3 Cross-layer couplings.**
  - `src/session-host/start-context.mjs` is imported by `src/setup/instruction-projections.mjs` and `scripts/project-agents.mjs`
    (T9): it cannot be deleted in T2-T3.
  - `src/runner/dispatch/{terminal-slot,worker-session-boot}.mjs` (runner/dispatch component, not this layer) are dead and
    block deleting the terminal-control client; slice D deletes them with that component's consent.
  - `.githooks/pre-commit` (repo tooling) imports `src/native/host-bin-path.mjs`, `src/holder-lock/{index,driver}.mjs`
    (T1 layer files) besides the beacon; slice B removes only the beacon import. A single `commit-gate` route op that also
    returns the lock verdict and identity would remove all three imports; that is T1's door widening (decide in council).
  - `scripts/plan-contract-check.mjs` imports `src/config/yaml.mjs` and `src/native/host-bin.mjs` and stages the addon
    (`scripts/lib/git-addon-stage.mjs`); with zero Node payload those go. See H5.
  - `scripts/fgos-session-start-hook.mjs` (Claude SessionStart hook of this repo, `.claude/settings.json`) imports
    `src/runner/paths.mjs`; whoever deletes that module must rewrite the hook.
  - `bin/fgos.mjs` `cleanup`/`compound`/`return` (T7 Work verbs) call `clearBeaconIfOwn`; slice B routes them to Rust.
  - `src/session-host/head-*.mjs` entries in `execution-s-node-seam.yaml` (owner T7): they can move in T2-T3, removing the
    three `allowed` entries in the same change (see (d)).
- **H4 Tumlum in Rust readers of the lineage folder.** The path `.fgos/runtime/session-rotation/<persona>-<name>` is
  spelled in `session-host/rust/src/rotation/handoff.rs:38-45` (slug-checked), `wiring/supervision.rs:1788-1794,3224`,
  `observe_sources/head_state.rs:211`, `doctor/session_host.rs:20`. The E2/E3 writer must use one door
  (`handoff.rs` lineage dir) and the readers move onto it in the same change (L10).
- **H5 Plan contract check (T8).** It is repo tooling (`plan-contract.md:10`: "other projects do not ship it") and a
  land gate of this repo (`.fgos/config.yaml:328`). Options: (a) keep it a Node script and give it a YAML/host path that
  survives the Node payload's removal (when T7/T9 delete `src/config/yaml.mjs`, `src/native/host-bin.mjs`); (b) port the
  contract rules into `packages/supervision/rust` behind the existing `resource-check` verb, which ships the check to
  every project (a feature addition under RUL104: owner choice). Recommendation: (a) now, inline plan-sections (slice F);
  decide (b) with T9.
- **H6 Byte-compatible state.** Lineage files (contract `packages/session-host/contracts/rotation-files.v1.json`),
  head-request tickets and `.progress` sidecars (`packages/run-supervisor/contracts/head-request.v1.json`), the beacon
  (`packages/holder-lock/contracts/main-checkout-activity.v1.json`), the `session-rotation` lock in
  `packages/holder-lock/contracts/lock-registry.v1.json`. Rust writers must reproduce field names, the handoff filename
  `<yymmdd>-<hhmm>-<sid8>.md`, `Rotation id:` line, atomic replace order (handoff file before `latest.json`).
- **H7 Size.** session-host+rotation is ~3,800 Node prod lines: E1/E2/E3 are three sessions; E2+E3 land once.

## Answers to the specific questions

### (a) Q1: supersede HARDEN decision 76(b)?
- Decision 76 is `plans/261021-1118-harden-low-layers-bottom-up/plan.md:278` (2026-11-09 08:44): "(b) Delete-guard
  cost: give Codex, agy, omp and pi the same keyword prefilter Claude Code has; no native Rust hook unless a CLI cannot
  carry it." It is a **cost decision**: it chose the prefilter over a native hook as the fix for hook latency. The
  prefilter landed (lessons.md:96: "keyword prefilter for Codex, agy, omp, pi, per non-matching call 914 ms to 17 ms";
  data `packages/distribution/contracts/delete-guard-prefilter.v1.json`, rendered by `agent_hooks.rs`). 76(b) never
  said the verdict must stay in Node; it said no native hook *as the cost fix*.
- Under the fixed program goal (`src/*.mjs` empty, legacy-node payload gone) the verdict cannot stay in Node, so
  "keep 76(b)" in the sense of "hooks stay in Node" is impossible; the only alternatives are port or delete the guard.
  Q1's (b) row is no longer a real option.
- Recommendation: **(a) supersede 76(b)'s "no native Rust hook" clause, keep its prefilter clause.** The prefilter
  still saves a process start on about 70% of Bash calls; a native verdict cuts the matching calls from about 116-133 ms
  (program plan Q1: Node through the host) to the host's native hook cost (the same lane as `hook mailbox`). The guard
  fires on about 30% of agent Bash calls (9,210 of 31,000 in 22 sessions, about 17 min agent wait, program Q1). Scope of
  the answer: the delete guard in T2-T3 (slice A) and `decision-question` in T7 (phase 5, N3); the owner question is
  then a formality to record the supersede (it changes a recorded decision, so it is asked, in the batch).

### (b) C5: is the tier-8 name stale?
No. `packages/component-authority/model/layers.yaml:46-49` now reads:
```
      - name: T8-delivery
        meaning: "Work delivery lifecycle: choosing work, driving it to completion, and keeping it durable on main"
      - name: T7-domain
        meaning: "Skill and Domain: domain doctrines, domain workflows, and domain-specific capabilities; components domain-components, domain-registry-loader, coding-domain and group-thinking"
```
The text "Skill and Domain (no file today)" is gone from the model (last present before `1e7860f76e`, 2026-12-01,
"model declares four layerings"); `supervision` has `stack: T8-delivery` (components.yaml:773). C5 is closed; the phase
2 input line and the discussion §3 row (which still says `layers.json`) are stale.

### (c) N4: T8 = `supervision`; its Node files
Confirmed: `components.yaml:763-815`, `id: supervision`, `stack: T8-delivery`, `orchestration-ring: orchestrator`.
Paths: `src/portfolio/`, `packages/supervision/`, `core/watcher/`, `core/skills/fgos-supervisor/`,
`core/config-standard/{supervisor,watcher}.yaml`, `scripts/plan-contract-check.mjs`. Node files it still has:
- `src/portfolio/plan-sections.mjs` (82 lines; only importer `scripts/plan-contract-check.mjs:21`).
- `scripts/plan-contract-check.mjs` (816 lines; repo script, land gate + pre-commit).
`packages/portfolio/*.mjs` no longer exists. Every `supervisor`/`watcher` verb is native (route table). No other `.mjs`
under the component's paths (`git ls-files` of those paths shows only yaml/json/md and Rust).

### (d) Who reaches each src/session-host file, and can they move in T2-T3?
- Rust host -> Node: `fgos internal head-request` execs `head-request.mjs` (every confined head's policy verb);
  `head-request.mjs` spawns `head-start.mjs --request` (rotation executor); Rust supervisor spawns `fgos session
  start|stop|rotate` (`supervision.rs:1269,1436,1880`) which routes legacy -> bin -> head-request/head-stop/head-start;
  native `hook session-rotation` sends `session rotate|answered` through the socket -> Node route child.
- Legacy verbs (bin/fgos.mjs `session` case :3218-3305, `request` case :3310): start/rotate (head-request ->
  head-start, rotate.mjs), stop (head-stop + head-start.assertHeadArgs), list (head-request -> head-list), write/save
  (head-request-client), `request result` (head-request).
- Internal only: head-plan, head-grants, client, head-request-client (imported by the above); start-context also by
  `src/setup/instruction-projections.mjs` and `scripts/project-agents.mjs`.
- `execution-s-node-seam` (owner T7) lists head-start/head-request/head-stop only because they import
  `src/native/execution-door.mjs` (bindHeadSeatInHost, launchSessionInHost, providerCapacityStatePathsInHost,
  quarantineAccountInHost, listAssignmentRuns, loadRunnerConfigForDir; end-dead-attempt). Every one of those ops is
  already Rust (`fgos internal execution <op>`, `unit_run_host/session_attempt.rs`). Nothing in T5/T6/T7 has to move
  first, so **they can move in T2-T3**; the T2-T3 change removes their three `allowed` entries from
  `execution-s-node-seam.yaml` and leaves its `retiredBy` (T7) alone. Only `start-context.mjs` must wait for T9.
