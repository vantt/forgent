# T6 Workflow (program step S6b): Node-to-Rust inventory

Input to phase 0 (2026-12-14), written by a read-only inventory agent on `74d843425c`. `run-one <file>` is the one-file test door defined in `phase-00-recount.md`. The decisions that settle its open questions are in `phase-00-recount.md` §6; where they differ, §6 wins.

Worktree read: `/home/vantt/projects/forgent-worktrees/261124-1026-harden-next-round` at `74d843425c`. Read only.
Importer facts were recomputed with a comment-stripping import parser (`a comment-stripping import parser`,
output `its output`). It corrects three false edges in `graph.json`, all of them comment
mentions: `outcome.mjs -> attestation-store.mjs`, `bin/fgos.mjs -> outcome.mjs` and `loop.mjs -> bin/fgos-runner.mjs`.

## 0. Key findings (read first)

1. **There is no Rust Workflow code today.** Rust has only these pieces: the case path rules
   (`packages/execution/rust/src/case_paths/mod.rs`: `runs_root`, `run_dir_of`, `is_case_id`, `gate_answer_file`);
   the `advance` lock row (`packages/holder-lock/contracts/lock-registry.v1.json:38-44`); the admission
   *contract* (`packages/execution/rust/src/admission/mod.rs`, trait `CaseAdmission`); `dir_differs_from_cwd`
   (`apps/fgos/src/wiring/run.rs:435`); and the seat-binding `plan` op that `simulateUnitBindings` calls.
   - **Receiver:** a new crate `packages/workflow/rust` (`fgos-workflow`). The `workflow` component already exists
     (components.yaml, stack T6, owns "workflow guide and case ledger, admission port implementation, reservations
     and route events"). It has no Rust path. `execution-core` (T5) must not import Workflow
     (`admission/mod.rs:1-3`), and `runner` (alias `work-driver`, T8) is above it.
   - **Model change:** this is a new *path* of an existing component (`paths += packages/workflow/`), not a new
     component.
   - **Wiring:** the composition root (`apps/fgos/src/wiring/`) injects the native port into the engine.
2. **The area spec says the opposite.** `docs/platform/workflow/spec.md:10,251-257,448,625,655` (N14) says
   "Workflow stays Node, no Rust port of admission/projection".
   - N14's own review trigger is "when the Execution Core door moves to Rust, re-evaluate". S6a landed, so the
     trigger fired.
   - T6 must record a decision that supersedes N14 (mint the id with `fgos identity mint d-adr`). The program goal
     is fixed, so this is a recording step, not a product question.
3. **Three Rust-to-Node bridges are in scope, not one:**
   - `apps/fgos/src/wiring/run.rs:68` `PEER_MODULE` -> `src/workflow/admission-peer.mjs`.
   - The reverse direction: `src/native/execution-door.mjs:107` `serveAdmissionPeer` and `runUnitInHost(..., {caseAdmission})`.
     Node callers (`src/runner/work-dispatch.mjs:136`, `fanout-batch.mjs:106`, `operation-choice.mjs:2340`,
     `src/workflow/runner.mjs`, `case-gate.mjs`) serve the port to a spawned host over `engine/src/unit_run/peer.rs`
     (384 lines).
   - Rust supervision shells out `fgos workflow records --json` (`apps/fgos/src/wiring/supervision.rs:3817`).
   - `fgos questions` (native) asks the doctor bridge `work-questions`, whose `gates` half reads
     `src/workflow/case-projection.mjs` (`src/setup/doctor-bridge.mjs:107-124,172-178`).
4. **Coupling to T7 that keeps a Node kernel alive after T6.**
   - Work's lifecycle imports Workflow's pure kernel: `src/state/domain-registry.mjs:14-25` (`validateWorkflow`,
     `ROOT_STAGES` and 8 step helpers), `src/state/replay.mjs:15` (`resolveStepAlias`) and
     `src/runner/work-compat.mjs:12` (`stepById`).
   - That kernel pulls in `definition.mjs`, `guide-schema.mjs` and `steps.mjs`, and through `definition.mjs:10-11`
     also `src/runner/dispatch/run-timeout.mjs` and `src/runner/execution/outcome.mjs` (which pulls in
     `legacy-seat-read.mjs` -> `src/runner/capability-config.mjs`).
   - **About 1,170 Node lines can only go with T7** (named twin debt after W1 ports the validator). Everything
     else in `src/workflow` can be deleted in T6 once its T7 callers are moved (each is 1-3 lines; listed in §5).
5. **Most of `src/runner/dispatch` is already dead in production.**
   - Rust twins exist for all of it (`packages/execution/engine/src/{accounts,credentials,transport,confinement}`).
   - Only three production edges are left:
     - `definition.mjs -> run-timeout.mjs` (T7 kernel).
     - `domains/coding/harness/enrich-and-validate-contract.mjs:46 -> runner-config-error.mjs`, a 4-line re-export
       of `execution-door`; repointing it is one line.
     - Two frozen mailbox scripts: `scripts/lib/mailbox-live-confined.mjs:37` -> `provider-credential-renewal.mjs`
       (which pulls in probe, capacity, llm-accounts, provider-adapter and tier-cell), and
       `scripts/record-mailbox-hook-fixtures.mjs:1194` -> `worker-session-boot.mjs` (which pulls in worker-session
       and terminal-slot).
   - The door rows already say that the MAIL lane must re-measure before those twins go (`derive-executor-facts`,
     `global-fgos-directory`).
6. **The gate plan `261030-1029-harden-gate-door-two-levels` is `status: draft`, not built.**
   - Its branch `plan/gate-door-two-levels` points at `74d843425c` (main), with 0 commits.
   - Its Workflow touch is phase 02 only, and its line numbers are stale: consent is now at
     `case-admission.mjs:132-139`, not `:153-162`. See §5.3.
7. **Doctor:** 6 rows owned by `bridge:S6b`. Bodies are in `src/setup/registrations.mjs` (runner-patterns-config
   `:283-516`, workflow-capabilities-configured `:959-1011`) and in four helper files. All six can move to Rust in
   T6 (§3).

## 1. File table

Verdict legend: `delete` (dead code, a facade, or a twin whose Rust side exists), `port -> <crate>`,
`keep->T7` (it stays for the T7 kernel and is a twin after W1), `MAIL` (deletion waits for the mailbox lane's
frozen scripts).
Proposed crate: `packages/workflow/rust` = `fgos-workflow` (module given after `::`).
"Tests" is the count of test files that name the module (main ones named).

### 1a. src/workflow (33 files, 7,625 lines)

| path | lines | job | live? (prod callers) | existing Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| admission-peer.mjs | 29 | serves the case admission port to `fgos run` over stdio | Rust bridge `run.rs:68,159` | none (the trait in `execution/rust/src/admission`) | delete (W5b: run.rs builds the native port) | 2: native/execution-door, architecture |
| case-admission-port.mjs | 335 | Workflow's implementation of Execution's admission port (resolveBinding, admit, settle, recheckEffect, activityUnitOf, confinedWriteRefusal, nestedStartRefusal) | admission-peer; T7 `runner/work-dispatch.mjs:21`, `fanout-batch.mjs:5`, `operation-choice.mjs:22`; case-gate/start/verbs/runner | trait `fgos_execution::admission::CaseAdmission` | port -> `::admission::port` (W5b) | 5: case-admission-port, confined-nested-write, work-path-case-admission |
| case-admission.mjs | 301 | pure admission predicate over the projection (frame, MUST rows, human-consent, receipts, recheck) | case-admission-port | none | port -> `::admission::rules` (W5b); consent rows: §5.3 | 1: case-admission |
| case-bindings.mjs | 264 | worktree-to-case binding records + `.root` sentinel + inspect/repair | doctor `setup/workflow-case-checks.mjs`; port, close, runtime, start, verbs | `worktree_key` (addon, custody) | port -> `::bindings` (W2 read side, W5a write side) | 10: case-bindings, case-close, case-admission-port |
| case-close.mjs | 297 | close a case under advance and release quiet bindings; prune | case-verbs, runner | none | port -> `::close` (W5a) | 1: case-close |
| case-frame.mjs | 109 | a nested case charges or refunds its parent's frame | case-start | none | port -> `::admission::frame` (W5b) | 1 |
| case-gate.mjs | 127 | `workflow gate`: runs the project check over a case worktree as an activity receipt | case-verbs | `executionOp` custody (Rust) | port -> `::gate` (W5b) | 0 own (via cli tests) |
| case-inherit.mjs | 96 | take milestones over from a closed case of the same guide/request/commit | case-start, propose | none | port -> `::inherit` (W5b; W4 needs its read part) | 0 |
| case-lock.mjs | 141 | `advance` kernel mutex: acquire, recover tail, drain inbox, holder liveness | port, close, frame, start, verbs, dir-guard, runner | `fgos-holder-lock` (row `advance`) | port -> `::lock` over holder-lock (W5a; liveness read in W2) | 14 (fixture helper) |
| case-projection.mjs | 349 | fold of the case ledger: milestones, gates, reservations, frame, eligibility | doctor-bridge `work-questions`; most case files | none | port -> `::projection` (W2); consent fold: §5.3 | 7: case-projection, case-admission-port |
| case-runtime.mjs | 355 | runtime files beside the ledger: settle-pending, gate-answer rounds, drain | port, frame, gate, lock, verbs, runner | `gate_answer_file` (case_paths) | port -> `::runtime` (W5a); round `approved`: §5.3 | 1: case-runtime |
| case-start.mjs | 388 | open a case: sources, opening events, frame, detached spawn, `guideSha256` | verbs, index, propose, runner | none | port -> `::start` (W5c) | 3 |
| case-verbs.mjs | 429 | the verbs start/status/answer/resume/close/prune/records | `bin/fgos.mjs:2056`; index | none | port -> `apps/fgos/src/wiring/workflow.rs` (W2 status/records, W5a answer/close/prune, W5c start/resume) | 1 + cli tests |
| checked.mjs | 47 | validateWorkflow with the runner error class + seat checks | start, loader, seats, units-source | `checkDeclaredSeats` etc. (addon) | port -> `::definition` (W1) | 1 |
| definition.mjs | 378 | Workflow definition contract and validator (kernel) | **T7** `state/domain-registry.mjs`; start, checked | none | port -> `::definition` (W1); Node copy keep->T7 | 23 (domain-registry-compiled, packaged-definitions) |
| dir-guard.mjs | 71 | warn when `--dir` names another project than cwd | `bin/fgos.mjs:54,2066` (workflow verb only) | `run.rs:435 dir_differs_from_cwd` | delete (W5c: reuse the Rust fn, moved to a shared wiring helper) | 2: cli/dir-differs-from-cwd |
| guide-schema.mjs | 358 | guide model: milestones, activities, decision points, MUST rows (kernel) | definition (T7 path), admission, projection, propose* | none | port -> `::guide` (W1); Node copy keep->T7 | 3: guide-schema |
| index.mjs | 13 | re-export of the verbs for the CLI | `bin/fgos.mjs:1014,1050` (**T7 `discover`/`plan`**), 2071-2157 | n/a | delete (W5c; discover/plan branch -> host call) | 17 |
| legacy-ledger-read.mjs | 25 | reads pre-infrastructure `unit.complete` entries | store | none | port -> `::ledger::legacy` (W2); its own header asks to delete it one release after it landed, so check first whether any ledger still needs it | 1 |
| loader.mjs | 216 | catalog discovery (core then domains), `workflowPersonaScope` | `setup/workflow-catalog-reader.mjs`; start, propose, runner | `fgos-convention` domain dirs | port -> `::definition::catalog` (W1) | 9: workflow-loader-*, seats |
| propose-classify.mjs | 209 | slice kind/rigor from write paths (`slice-kinds.yaml`) | propose, propose-validate | `packages/write-scope` (globs) | port -> `::propose::classify` (W4) | 3 |
| propose-frame.mjs | 132 | frame counters from classified slices | propose | `resolveCollaboration` (execution) | port -> `::propose::frame` (W4) | 2 |
| propose-validate.mjs | 328 | check a proposal against the repo | propose | `unservedToolAbilitiesOf` (execution tools) | port -> `::propose::validate` (W4) | 1 |
| propose.mjs | 667 | `workflow propose` verb + `renderProposalText` (`bin/fgos.mjs:3570`) | bin | none | port -> `::propose` (W4) | 1 + cli/fgos-workflow-propose |
| records.mjs | 35 | scheduling records per open activity | case-verbs (`workflow records`) <- Rust `supervision.rs:3817` | none | port -> `::records` (W2); supervision calls it in-process | 1: records |
| ref-digests.mjs | 164 | digests of context refs, step subject, unit-run reports; `seatsEcho` | bin:2111; most case files | `reportDigest` (addon) | port -> `::digests` (W2) | 7 |
| runner.mjs | 421 | Playbook proposer: holds advance, admits, runs Units (`runUnitInHost`) | case-verbs | engine `HostUnitRun::run_unit` | port -> `::proposer` (W5c), in-process engine call | 0 own (flow/resume tests) |
| seat-providers.mjs | 50 | which executor/provider served each seat | case-verbs (status) | `seatKeyOf` (run_result) | port -> `::projection::seats` (W2) | 1 |
| seats.mjs | 190 | `--seats` panel specialisation (pure) | start, verbs | none | port -> `::definition::seats` (W1) | 2: seats, core-workflow-seats |
| steps.mjs | 124 | step helpers (kernel) | **T7** domain-registry, replay, work-compat; doctor catalog reader; definition, propose, runner, seats | none | port -> `::steps` (W1); Node copy keep->T7 | 5 |
| store.mjs | 433 | case ledger JSONL: create, durable append under hold, read fail-closed, tail recovery, state fold | 11 workflow files | none | port -> `::ledger` (W2 read, W5a write) | 26 |
| unit-handoff.mjs | 443 | what a Unit is handed; write chain; worktree checkout/commit/cleanup | port, start, propose, runner | `fgos-git` worktree ops (`apps/fgos/src/wiring/worktree.rs`) | port -> `::handoff` (W5c) | 4: unit-handoff, unit-handoff-raise-door, runner-worktrees |
| units-source.mjs | 101 | `--units` file -> one-off Workflow | start | `validate_unit` (`execution/rust/src/unit`) | port -> `::definition::units` (W1) | 3 |

### 1b. src/runner/dispatch (15 files, 4,972 lines; the tier-5 live rest)

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| assignment-layout.mjs | 4 | re-export of `assignmentDir`/`listAssignmentRuns` | nobody | `run-supervisor/rust/src/assignment_layout.rs` | delete (S1) | 1 (assignment-enumerator-guard, a guard test) |
| confinement/authority.mjs | 3 | re-export of `seatSessionDir` | nobody | `execution/rust/src/seat_session.rs` | delete (S1) | 0 |
| confinement/attestation-store.mjs | 355 | attestation records | test only | `engine/src/confinement/driver` | delete (S1) + retire its golden recorder | 2: dispatch-r9-performance-cache, golden-recorders/confinement-driver |
| confinement/cleanup.mjs | 597 | ownership markers, home cleanup | test only | `engine/src/confinement/cleanup/mod.rs` (header: "Twin of cleanup.mjs") | delete (S1) | 5: reaper-fence, credential-hygiene, provider-credential-renewal, golden-recorders/confinement-cleanup |
| runner-config-error.mjs | 4 | re-export of `RunnerConfigError` | `domains/coding/harness/enrich-and-validate-contract.mjs:46` | `execution/rust/src/runner_config` | delete (S1; repoint the harness to `src/native/execution-door.mjs`) | 5 (import path only) |
| run-timeout.mjs | 21 | floor/ceiling of a run timeout | `workflow/definition.mjs:10` (T7 kernel) | `engine` timeout checks | keep->T7 | 1 |
| tier-cell.mjs | 64 | parse a tier cell | provider-adapter | `execution/rust/src/tier_cell.rs` | MAIL | 1 |
| provider-adapter.mjs | 337 | provider family, policy flags | llm-accounts | `engine/src/transport/provider_adapter.rs` | MAIL | golden-recorders/transport |
| llm-accounts.mjs | 286 | the machine's LLM accounts | provider-capacity | `execution/rust/src/accounts.rs`, `engine/src/accounts` | MAIL | 2 |
| provider-capacity.mjs | 1,050 | inventory, leases, classifier | llm-accounts, probe, renewal | `engine/src/accounts/*` | MAIL | 11 (provider-pool-lease, per-cli-credential-sources, head-start, ...) |
| provider-credential-probe.mjs | 179 | live credential probe | renewal | `engine/src/accounts/credential_probe.rs` | MAIL | 4 |
| provider-credential-renewal.mjs | 1,633 | refresh-ahead and write-back | `scripts/lib/mailbox-live-confined.mjs:37`, cleanup | `engine/src/credentials/*` (`read_credential_expiry`, `DEFAULT_REFRESH_AHEAD_MIN_THRESHOLD_MS`) | MAIL | 4 + golden-recorders/credentials |
| terminal-slot.mjs | 103 | a round's terminal slot | worker-session-boot | `engine/src/transport/terminal_slot.rs` | MAIL | 1 |
| worker-session.mjs | 112 | worker herdr session addressing | worker-session-boot | `engine/src/transport/worker_session.rs` | MAIL | 1 |
| worker-session-boot.mjs | 224 | bring a worker session up | `scripts/record-mailbox-hook-fixtures.mjs:1194` | `engine/src/transport/worker_session_boot.rs` (`ensure_worker_session`) | MAIL | 2 + live/mailbox-wake-probe |

### 1c. src/runner/execution, src/seat-binding, bin, src/setup Workflow bodies

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| runner/execution/bind.mjs | 135 | Node bind facade (`bind`, `explainSeat`, `bindWorkSeat`, `preflightOf`) | T7 `src/runner/loop.mjs:83`; doctor seat-binding-checks, blind-steps | `execution/rust/src/bind.rs` + `fgos-seat-binding` | T6 removes its 2 doctor callers; file keep->T7 (loop) | 5: bind, bind-committed-config, account-pin |
| runner/execution/outcome.mjs | 115 | seat outcome table, exit codes | `workflow/definition.mjs:11` (T7 kernel) | `run-result::derive_outcome`, `execution/rust/src/outcome` | keep->T7 | 3 |
| runner/execution/legacy-seat-read.mjs | 172 | reads old seat records | outcome | `unit_run_host/records.rs` | keep->T7 | 1 |
| seat-binding/client.mjs | 232 | Node client of `fgos internal seat-binding` | bind.mjs; doctor x2; `workflow/case-start.mjs:13` | `wiring/seat_binding.rs`, `fgos-seat-binding` | after T6 only bind.mjs (T7) calls it; keep->T7 | 4 (client) |
| bin/fgos-runner.mjs | 159 | the Work runner loop CLI (`runOnce`/`runWatch`) | spawned: release shim `bin/fgos-runner` (`scripts/build-rust-distribution.mjs:148-154`), gateway `apps/fgos-gateway/src/gateway.rs:1178`, `package.json:11` | none | **not T6**: program row S7 owns it (`261114-2051/plan.md:112`); goes with `src/runner/loop.mjs` | 8-9 (e2e runner-loop, release-tree) |
| setup/workflow-case-checks.mjs | 46 | doctor sentinel + bindings rows | registrations | none | port -> `apps/fgos/src/wiring/doctor/workflow.rs` over `fgos-workflow::bindings` (W3b) | 1 |
| setup/seat-binding-checks.mjs | 190 | doctor `seat-binding-dry-bind` | registrations | `fgos-seat-binding`, `execution/rust/src/bind.rs` | port -> `doctor/workflow.rs` (W3a) | 2 |
| setup/blind-steps-proven-pools.mjs | 150 | doctor `blind-steps-use-proven-pools` (`BLIND_PROVEN_PAIRS` table) | registrations | bind explain | port -> `doctor/workflow.rs` (W3a) | 2 |
| setup/workflow-catalog-reader.mjs | 52 | the doctor's view of the Workflow catalog | registrations, the two checks above | `fgos-workflow::definition::catalog` (W1) | delete (W3a) | 1 |
| setup/registrations.mjs (bodies only) | ~290 of 1,079 | `checkRunnerPatternsConfig` `:277-516`, `workflowCapabilityUses`/`checkWorkflowCapabilitiesConfigured` `:959-1011`, six `registerCheck` calls `:658,1008,1056-1079` | doctor bridge | `fgos-execution` runner_config/patterns/tools | port bodies -> `doctor/execution.rs` (runner-patterns-config) and `doctor/workflow.rs` (capabilities) (W3a); remove the entries | setup/registrations, yaml-parse-failures |

## 2. Routes

| route / Node-served kind | Node handler | verdict | evidence (callers) |
|---|---|---|---|
| `workflow records` | `bin/fgos.mjs:2055-2058` -> case-verbs `workflowRecords` -> records.mjs | port -> native subcommand (W2) | Rust `supervision.rs:3817` subprocess, which becomes an in-process call to `fgos_workflow::records`; `core/watcher/briefs/periodic-review.md` |
| `workflow status` | `:2116-2119` | port (W2) | 17 docs/skills (fgos-advise, fgos-architecture-panel, fgos-routing, ...) |
| `workflow propose` (+ text render `:3569-3570`) | `:2136-2143` | port (W4) | fgos-cook SKILL + 3 references |
| `workflow answer` | `:2120-2127` | port (W5a); `--approve` consent: §5.3 | 13 (fgos-coding-driving, fgos-group-thinking, ...) |
| `workflow close`, `workflow prune` | `:2128-2135` | port (W5a) | close: 4 (coordination-driver, fgos-cook); prune: specs only |
| `workflow gate` | `:2144-2155` | port (W5b) | fgos-cook/references/case-and-doors.md |
| `workflow start`, `workflow resume` (detached advance) | `:2070-2115,2156-2163` | port (W5c) | start 50, resume 7 |
| `workflow operations` (default branch `:2165-2167`) | `src/verbs/state/read.mjs:15 workflowUseCase` over `state/domain-registry` | **Question Q2**: delete as unused (only `docs/platform/workflow/spec.md` and `docs/platform/work-state/spec.md` mention it; 0 skill callers), or leave it to T7. `read.mjs` is also in the gate plan's phase-05 footprint | `rg -l "fgos workflow operations" core domains .githooks` = none |
| Rust -> Node peer `run.rs:68 PEER_MODULE` | admission-peer.mjs | delete (W5b): `LazyPeer` becomes an in-process `fgos_workflow::admission::Port` | door `case-admission-crosses-...` |
| Node -> Rust port-serving (`execution-door.mjs:107 serveAdmissionPeer`, `runUnitInHost`/`executionOp` with `caseAdmission`) | execution-door + 5 callers | delete (W5b): `execution_routes.rs` builds the native port; T7 callers drop the argument (one line each) | `engine/src/unit_run/peer.rs`, `packages/execution/contracts/admission-peer/admission-peer.v1.json` retire |
| doctor-bridge `work-questions` (`gates` half) | `doctor-bridge.mjs:107-124,172-178` | port (W2): `apps/fgos/src/wiring/questions.rs` reads gates natively; the bridge keeps `asks` (T7) | `bridge.rs:287` |
| T7 verbs `discover`/`plan`, bound-item branch | `bin/fgos.mjs:1013-1024,1049-1060` -> `statusWorkflow`/`resumeWorkflow` | W5c: replace with a host call (`fgos workflow status|resume <id> --json`) or a guidance-only answer (Q3) | `work.workflowRunId` is still an editable field (`src/state/store.mjs:173`) |
| `fgos-runner` shim | bin/fgos-runner.mjs | T7 (S7 row) | gateway `/v1/runner/tick` |

The `workflow` route becomes `native` only when `operations` is decided (Q2). Until then use `native_subcommands`,
as `doc`, `hook` and `session` already do in `command-routes.json`.

## 3. Door rows and doctor rows

### Door rows (`packages/component-authority/model/doors/*.yaml`)

| row | what T6 does |
|---|---|
| `case-admission-crosses-the-process-boundary-only-through-the-peer-protocol` (retiredBy `S6b: ...`) | **Delete the row** in W5b. The job ends, because no process boundary is left. Delete its allowed files: `engine/src/unit_run/peer.rs`, the peer part of `run.rs`, the port-serving part of `execution_routes.rs`, `serveAdmissionPeer` in `execution-door.mjs`, and `admission-peer.mjs`. Retire the contract `admission-peer.v1.json` |
| `execution-s-node-seam` (retiredBy T7) | W5c/W6: remove the 27 `src/workflow/*` entries plus `setup/seat-binding-checks.mjs` (W3a), `runner/dispatch/assignment-layout.mjs`, `confinement/authority.mjs` and `runner-config-error.mjs` (S1). `retiredBy` already names no step; T7 entries stay |
| `node-callers-reach-execution-only-through-its-seam-...` (retiredBy T7) | W3a: remove `setup/seat-binding-checks.mjs` and `setup/blind-steps-proven-pools.mjs`. `workflow/definition.mjs` stays (T7 kernel). Keep the domains harness (S1 repoints it to the seam itself) |
| `the-node-bind-facade-has-only-its-named-callers` (retiredBy T7) | W3a: remove the two doctor files; only `src/runner/loop.mjs` remains |
| `choose-an-executor-...-seat-binding-crate-ask-bind` (retiredBy empty, a lasting door) | W3a: remove allowed `src/setup/seat-binding-checks.mjs` (count 1). The Rust row asks `fgos-seat-binding`/`execution::bind` directly; reword `reason` to drop "the seat-binding checks" |
| `footprint-write-scope-overlap-rule` (retiredBy `S7: ...`) | W4: remove `src/workflow/propose-classify.mjs` and `propose-validate.mjs` (the Rust port calls `packages/write-scope`). Rewrite `retiredBy` to `261124-1026-harden-next-round#T7: ...` (no step name) |
| `list-run-directories` (retiredBy `S7: ...`) | W6: after T6, no Node caller of `runsRoot`/`runDirOf`/`isCaseId` is left (the only non-Workflow caller, `doctor-bridge.mjs`, loses its gates half in W2). Remove the `execution-door.mjs` and `node-addon/src/execution.rs` entries and their exports, which makes it a lasting Rust-only door. Rewrite `retiredBy` with no step name; it can be closed in T6 |
| `derive-executor-facts`, `global-fgos-directory` (retiredBy T7, debt: provider-adapter/capacity/llm-accounts) | Slice S1b (MAIL-gated): the debt entries go when the twins are deleted; until then, unchanged |
| `process-control-signal` | S1b: remove allowed `src/runner/dispatch/provider-credential-probe.mjs` when it is deleted |
| *new, needed:* a twin row for "workflow definition validation" | W1: Rust `fgos-workflow::definition` owns the job. Node `definition.mjs`, `guide-schema.mjs` and `steps.mjs` become debt with `retiredBy: 261124-1026-harden-next-round#T7: domain-registry, replay and work-compat move to Rust`. This also settles an authority overlap: `domain-registry-loader` (T7) "owns workflow definition validation" and should become a consumer |

### Doctor rows (owner `bridge:S6b`, `packages/distribution/contracts/doctor-registry.v1.json`)

| row | Rust receiver | what changes |
|---|---|---|
| `runner-patterns-config` | `apps/fgos/src/wiring/doctor/execution.rs` over `fgos-execution` runner_config/patterns (`checkCatalog`, `detectRetiredPatternKeys` are already addon calls into Rust) + `fgos-workflow` catalog (loop-bound warnings for activities) | owner -> `rust:execution`; body `registrations.mjs:277-516` deleted. It shells `fgctl status --json` (`:446`); keep that or drop it (it is information only) |
| `workflow-capabilities-configured` | `doctor/workflow.rs` (new) over `fgos-workflow` catalog + `execution/rust/src/tools.rs` (unserved tool abilities) | owner -> `rust:workflow`; `registrations.mjs:959-1011` deleted |
| `seat-binding-dry-bind` | `doctor/workflow.rs` over catalog + `fgos-seat-binding` plan/bind | owner -> `rust:workflow` (or `rust:seat-binding`); `seat-binding-checks.mjs` deleted; the `judge` list is rewritten to the Rust paths |
| `blind-steps-use-proven-pools` | same; move `BLIND_PROVEN_PAIRS` (with its evidence comment) into the Rust module | owner -> `rust:workflow`; `blind-steps-proven-pools.mjs` deleted |
| `workflow-case-binding-sentinel` | `doctor/workflow.rs` over `fgos-workflow::bindings` | owner -> `rust:workflow`; the sentinel fix ports too |
| `workflow-case-bindings` | same | per `plans/261106-1216-doctor-readiness-only/phase-09-work-handoff.md:21,37`: `pointer: true`; it warns "N binding problem(s); run `fgos workflow status <case>`", costs ≤ 250 ms and keeps only the sentinel fix under its id. Its owning test asserts the warning. Add a row to the pointer table in `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` §3 |

The S4 item still applies (`261115-1501.../plan.md:541-544`): restore the parity runner from history for these
rows and keep the S4 doctor fixtures.
The `bridge:S6b` label then disappears, and `test/architecture.test.mjs`'s label regexes must be updated with it.

## 4. Implementation slices

**Order:** S0 -> {S1 ∥ W1} -> W2 -> {W3a ∥ W4} -> W3b -> W5a -> W5b -> W5c -> W6.

**Landing:**
- Read-only flips (W2, W3, W4) can land as each one finishes.
- **The writers (W5a-c) should land as one drop** (one branch, one land). Otherwise the case ledger has two writers
  (Node and Rust) between landings. The format is the same and the `advance` kernel mutex serialises them, but it
  is still a twin (L10). This is the "one big step with a reverse path" lens of the plan law.

**Shared-file note:** every Rust slice adds a module to `packages/workflow/rust/src/lib.rs`. W1 should declare all
module names, so that the parallel slices W3a and W4 do not collide there. The `bin/fgos.mjs` and
`command-registry.mjs` edits are serial (W2 -> W4 -> W5c).

| id | title | depends | footprint (writes) | Node deleted | Rust created/modified | routes retired | Node tests retired -> owner now | new Rust tests | proof commands | size (Node -, Rust +, tests ±) | rollback |
|---|---|---|---|---|---|---|---|---|---|---|---|
| S0 | Council + model: supersede N14, crate authority, definition-authority overlap, door `retiredBy` rewrites | - | `docs/platform/workflow/spec.md`, `packages/component-authority/model/components.yaml` (`workflow.paths += packages/workflow/`, `domain-registry-loader` owns "consumes"), `doors/footprint-write-scope-overlap-rule.yaml`, `doors/list-run-directories.yaml`, the new twin door yaml, root `Cargo.toml` (member) | 0 | crate skeleton `packages/workflow/rust/{Cargo.toml,src/lib.rs}` | - | - | - | `fgos authority check`; `cargo build -p fgos-workflow`; `node scripts/plan-contract-check.mjs` | docs +150 | revert |
| S1 | Delete dead dispatch facades and test-only twins | - (parallel with W1) | `src/runner/dispatch/{assignment-layout,confinement/authority,confinement/attestation-store,confinement/cleanup,runner-config-error}.mjs`, `domains/coding/harness/enrich-and-validate-contract.mjs:46`, their tests and golden recorders, `test/node-files-baseline.txt`, `packages/git/contracts/mutation-census.v1.json` (regen), door yamls `execution-s-node-seam` | ~963 | none (the Rust twins own the behaviour) | - | `dispatch-confinement-reaper-fence`, `dispatch-confinement-credential-hygiene`, the cleanup half of `provider-credential-renewal.test`, `dispatch-r9-performance-cache`, `golden-recorders/confinement-{cleanup,driver}.recorder.mjs` -> `cargo test -p fgos-execution-engine` (`engine/src/confinement/cleanup`, driver tests; their frozen vectors stay) | none | `cargo test -p fgos-execution-engine`; `npm test` | Node -963, tests -~1,500 | revert; no state touched |
| S1b | Delete the remaining dispatch twins (**MAIL-gated**) | MAIL repoints `scripts/lib/mailbox-live-confined.mjs` and `scripts/record-mailbox-hook-fixtures.mjs` to the host, or retires them | `src/runner/dispatch/{tier-cell,provider-adapter,llm-accounts,provider-capacity,provider-credential-probe,provider-credential-renewal,terminal-slot,worker-session,worker-session-boot}.mjs` + tests + 3 door yamls | ~3,988 | none | - | provider-*/llm-accounts/tier-cell/terminal-slot/worker-session* tests and recorders -> engine `accounts`, `credentials`, `transport` tests | none | `cargo test -p fgos-execution-engine -p fgos-execution`; `npm test` | Node -3,988, tests -~6,000 | revert |
| W1 | Definition kernel in Rust: guide, definition, steps, checked, seats, units-source, catalog/loader | S0 | `packages/workflow/rust/src/{guide,definition,steps,seats,units,catalog}.rs`, `packages/workflow/contracts/definition/*.json` (vectors recorded from Node), `packages/workflow/rust/tests/definition.rs` | 0 (Node is still used) | as listed; depends on `fgos-convention` (domain dirs), `fgos-execution` (unit/seat checks), `fgos-yaml-doc` | - | none yet | vectors from `definition.test`, `guide-schema.test`, `seats.test`, `units-source.test`, `workflow-loader-*.test` | `cargo test -p fgos-workflow` | port ~1,414; Rust +~1,900; tests +~900 | revert; no state |
| W2 | Ledger read side, projection, bindings read, records, digests; `status` + `records` native; supervision and questions in-process | W1 | `packages/workflow/rust/src/{ledger,projection,bindings,records,digests,lock}.rs` (read side), `apps/fgos/src/wiring/workflow.rs` (new), `supervision.rs:3800-3830`, `questions.rs`, `src/setup/doctor-bridge.mjs` (drop gates), `command-routes.json` (`native_subcommands: [records, status]`), `host-runtime/rust/src/catalog.rs`, `bin/fgos.mjs:2055-2058,2116-2119` | records.mjs 35, legacy-ledger-read 25 (if still needed, port it), the `workflowRecords`/`statusWorkflow` bodies in case-verbs (~120) | as listed | `workflow records`, `workflow status` | `records.test`, `case-projection.test` (read cases), `workflow-store-ledger` read cases, `work-questions` gates -> `cargo test -p fgos-workflow --test projection`, the `cli_tests.rs` wiring proof | projection over the same ledgers (fixtures copied from `test/helpers/workflow-case-fixture.mjs`) | `cargo test -p fgos-workflow -p fgos`; `run-one test/cli/fgos-workflow.test.mjs` | port ~1,080; Node -~180; Rust +~1,500; tests ±0 | revert; reads only. **Consent fold: §5.3** |
| W3a | Five doctor rows to Rust (not bindings) | W1 | `apps/fgos/src/wiring/doctor/{workflow.rs (new),execution.rs,mod.rs}`, `doctor-registry.v1.json` (owners), `src/setup/registrations.mjs` (remove bodies and entries), delete `src/setup/{seat-binding-checks,blind-steps-proven-pools,workflow-catalog-reader}.mjs`, 3 door yamls | ~392 + ~290 bodies in registrations | as listed | bridge rows -5 | `setup/seat-binding-dry-bind`, `setup/blind-steps-proven-pools-check`, the matching cases of `setup/yaml-parse-failures` and `setup/registrations` -> `cargo test -p fgos` doctor tests; parity runner restored from history | one per row | `cargo test -p fgos`; `npm run fgos:dev -- doctor --json` | Node -~680; Rust +~900; tests -~600/+~500 | revert |
| W3b | Bindings sentinel row + bindings pointer row | W2, W3a | `doctor/workflow.rs`, registry (`pointer: true`), `setup-doctor-registry.md` §3, delete `src/setup/workflow-case-checks.mjs` and its registrations lines | 46 + ~10 | `fgos-workflow::bindings::inspect` | bridge rows -2 | `setup/workflow-case-checks.test` -> Rust pointer test (asserts the warning) | pointer test | `cargo test -p fgos` | Node -56; Rust +~150 | revert |
| W4 | `workflow propose` native | W2 (inherit candidates read the projection) | `packages/workflow/rust/src/propose/{mod,classify,frame,validate}.rs`, `wiring/workflow.rs`, `bin/fgos.mjs:2136-2143,3569-3570`, routes (`native_subcommands += propose`), `doors/footprint-write-scope-overlap-rule.yaml` | propose 667, classify 209, frame 132, validate 328 = 1,336 | as listed; uses `packages/write-scope`, execution `resolveCollaboration`/tools | `workflow propose` | `propose*.test` (4 files, ~1,200 lines) -> `cargo test -p fgos-workflow --test propose` (vectors); keep `cli/fgos-workflow-propose.test` as the wiring proof | propose vectors | `cargo test -p fgos-workflow`; the cli propose test | Node -1,336; Rust +~1,700; tests -~1,200/+~800 | revert; writes nothing |
| W5a | Ledger write side, advance lock, runtime inbox, bindings write, close/prune/answer | W2 | `packages/workflow/rust/src/{ledger,lock,runtime,bindings,close}.rs`, `wiring/workflow.rs`, `bin/fgos.mjs:2120-2135`, routes | store write half (~250), case-lock 141, case-runtime 355, case-close 297, bindings write half (~150) ≈ 1,190 (deleted in W5c, because start still imports them) | as listed; `fgos-holder-lock` `advance` row; `durable-file` for append + fsync | answer, close, prune | `case-runtime`, `case-close`, `case-bindings`, `workflow-store-ledger` (write cases), `workflow-runner-lock-status` -> Rust tests | byte-compat vectors: append lines, tail recovery, settle-pending fold, gate rounds | `cargo test -p fgos-workflow`; `cli/fgos-case-doors.test` | port ~1,190; Rust +~1,600 | **one drop with W5b-c**; state: case dirs under `.fgos/workflow-runs/` (format unchanged) |
| W5b | Native admission port; peer and port-serving deleted; `workflow gate` native | W5a | `packages/workflow/rust/src/admission/{mod,rules,port,frame}.rs`, `inherit.rs`, `gate.rs`, `apps/fgos/src/wiring/{run.rs,execution_routes.rs}`, `engine/src/unit_run/peer.rs` (delete), `packages/execution/contracts/admission-peer/` (delete), `src/native/execution-door.mjs` (`serveAdmissionPeer`, port plumbing), `src/runner/{work-dispatch,fanout-batch,operation-choice}.mjs` (drop import + arg), the door yaml (delete) | case-admission 301, case-admission-port 335, case-frame 109, case-inherit 96, case-gate 127, admission-peer 29 = 997 (+ ~120 in execution-door) | as listed | `workflow gate`; the run.rs bridge | `case-admission`, `case-admission-port`, `confined-nested-write`, `case-authority`, `conductor-case`, `work-path-case-admission` -> `cargo test -p fgos-workflow --test admission`; `engine/tests/unit_run.rs` peer cases -> an in-process port fake | admission vectors | `cargo test -p fgos-workflow -p fgos-execution-engine -p fgos` | Node -~1,117; Rust +~1,300 -384 (peer.rs) | one drop. **Consent rules: §5.3** |
| W5c | Start/resume, Playbook proposer, unit hand-off; the rest of `src/workflow` deleted | W5b | `packages/workflow/rust/src/{start,proposer,handoff}.rs`, `wiring/workflow.rs`, `bin/fgos.mjs` (workflow case `:2053-2168` except `operations`; dir-guard import `:54`; discover/plan `:1013-1024,1049-1060`), routes, `src/workflow/*` except the kernel trio, `test/workflow/*` | case-start 388, runner 421, unit-handoff 443, case-verbs rest ~250, dir-guard 71, index 13, seat-providers 50, ref-digests 164, checked/loader/seats/units-source 554, plus the W5a files = ~4,300 deleted | as listed; engine `HostUnitRun::run_unit` in-process; `fgos-process` detached spawn; `fgos-git` worktree ops | start, resume (`workflow` -> native, except `operations`) | `playbook-proposer`, `workflow-runner-*` (6 files), `units-runner`, `unit-handoff*`, `core-workflow-seats`, `discussion-workflows`, ... -> Rust tests; keep `cli/fgos-workflow.test`, `cli/fgos-case-doors.test` and `cli/dir-differs-from-cwd.test` as wiring proofs | proposer flow with a fake engine host | `cargo test --workspace`; `npm test` | port ~1,500; Node -~4,300; Rust +~2,000; tests -~7,500/+~2,500 | one drop; detached advance log path is unchanged |
| W6 | Seam shrink and close | W5c | `src/native/execution-door.mjs` (~40 exports used only by T6: `CaseAdmissionRefusedError`, `custodyHeld`, `gateAnswerFile`, `judgeUnitRun`, `removeUnitRun`, `releasedUnitRunSettle`, `runDirOf`, `seatKeyOf`, `worktreeKey`, `snapshotRunnerConfig`, ...; recompute with the script in §0), `packages/execution/node-addon/src/execution.rs` (matching fns), `doors/list-run-directories.yaml`, `doors/execution-s-node-seam.yaml`, `test/architecture.test.mjs`, `test/node-files-baseline.txt`, `mutation-census.v1.json`, `docs/platform/workflow/spec.md` (size table §448, F-rows), changelog.d | ~250-350 in execution-door | addon fns removed | - | `native/execution-door.test` cases for the removed exports (the behaviour is owned by Rust crate tests) | none | `cargo test --workspace`; `npm test`; `fgos authority check` | Node -~300; Rust -~200 | revert |

**Net estimate for T6 (excluding S1b):**
- Node: about -8,400 (src/workflow ~6,450, dispatch S1 ~960, setup ~740, execution-door ~300).
- Rust: about +10,500 gross, -600 deleted (peer.rs, addon).
- Tests: about -11,000 Node, +5,000 Rust.
- S1b adds about -4,000 Node.

After T6, about 1,170 Node lines stay as T7 debt: `definition.mjs`, `guide-schema.mjs`, `steps.mjs`,
`run-timeout.mjs`, `outcome.mjs` and `legacy-seat-read.mjs`. So do `bind.mjs` and `seat-binding/client.mjs`
(367 lines, the `loop.mjs` caller) and `bin/fgos-runner.mjs`.

## 5. Hard spots and questions

### 5.1 Product and decision questions

- **Q1. N14 supersede.** The program goal is fixed, but `docs/platform/workflow/spec.md` N14 forbids the move
  (`:625` lists "port Rust admission/projection" under "not proposed").
  - T6 needs a decision entry (`fgos identity mint d-adr`) in the spec's decision history, citing the fired trigger
    (`:655`).
  - Recommendation: record it in S0; it is not an owner question.
- **Q2. `workflow operations`.** It is unused by skills, reads the Work domain registry, and its handler lives in
  `src/verbs/state/read.mjs`, which is in the gate plan phase-05 footprint.
  - (a) delete the subcommand in W5c (only the `bin/fgos.mjs` branch and its two spec lines; `workflowUseCase` goes
    with T7);
  - (b) keep it on Node until T7, so `workflow` stays `legacy-cli` with `native_subcommands`.
  - Recommendation: (a).
- **Q3. `discover`/`plan` on an item with `workflowRunId`** (T7 verbs).
  - (a) host call to `fgos workflow status|resume --json` (behaviour kept, 2 call sites);
  - (b) return only the guidance line.
  - Recommendation: (a).
- **Q4. Doctor row owner label** for `seat-binding-dry-bind` and `blind-steps-use-proven-pools`: `rust:workflow` or
  `rust:seat-binding`. Recommendation: `rust:workflow`, because the subject is the Workflow catalog.

### 5.2 Cross-layer couplings (what blocks deleting files before T7)

| still imported after T6 by (T7) | file in T6 scope | consequence |
|---|---|---|
| `src/state/domain-registry.mjs:14-25`, `src/state/replay.mjs:15`, `src/runner/work-compat.mjs:12` | definition, guide-schema, steps (+ run-timeout, outcome, legacy-seat-read via `definition.mjs:10-11`) | stay as twin debt until T7 (new door row, §3) |
| `src/runner/loop.mjs:83` | runner/execution/bind.mjs -> seat-binding/client.mjs | stay until T7 (door retiredBy T7 already) |
| `src/runner/{work-dispatch:21,136; fanout-batch:5,106; operation-choice:22,2340}.mjs` | case-admission-port | W5b edits these T7 files (drop the argument); the Rust host builds the port |
| `bin/fgos.mjs:1014,1050` (discover/plan) | workflow/index.mjs | W5c edits (Q3) |
| `src/setup/doctor-bridge.mjs:175` (work-questions) | case-projection | W2 moves the gates half to `questions.rs` |
| `domains/coding/harness/enrich-and-validate-contract.mjs:46` (reached from `work-dispatch.mjs`) | runner-config-error | S1 repoints it to `src/native/execution-door.mjs` |
| `scripts/lib/mailbox-live-confined.mjs:37`, `scripts/record-mailbox-hook-fixtures.mjs:1194` (MAIL, frozen) | provider-credential-renewal, worker-session-boot (+ closure) | S1b waits for MAIL, else T7 |
| `test/rust-host/release-tree.test.mjs:77` imports `src/workflow/loader.mjs` from a staged payload | loader | W5c: point the probe at another payload module or at the Rust catalog |
| release shim `bin/fgos-runner`, gateway `/v1/runner/tick` | bin/fgos-runner.mjs | T7 |

### 5.3 The gate plan (`plans/261030-1029-harden-gate-door-two-levels`)

**Status:** `draft`. Branch `plan/gate-door-two-levels` = main (0 commits). The plan says it is built "with the Work
batch after T5". Its only Workflow footprint is phase 02 (`phase-02-...md`, "Modify"):
- `case-admission.mjs` human-consent rows (now `:132-139`, not `:153-162`);
- `case-projection.mjs` consent fold (now `:81-95,109-124`; the plan cites `:109-117,158-163`);
- `case-verbs.mjs` `answer --approve` and `subjectDigest` stamping (the plan cites `:166-181`; the answer path is now
  around `:200-215`);
- `case-runtime.mjs` round `approved` (now `:172,239-248`; the plan cites `:170-187`).

It also reuses (does not modify) `stepSubjectDigest` (in `ref-digests.mjs`). Phases 04-06 touch
`src/runner/iron-law-gate.mjs`, `src/evolve/iron-law.mjs`, `src/intake/*`, `src/state/*`, `src/verbs/merge/*` and
`src/verbs/state/read.mjs`. None of these is in T6 scope except `read.mjs`, which holds `workflow operations` (Q2).

- **T6 slices that touch the excluded lines:**
  - W2: the projection consent fold.
  - W5a: answer `--approve` and the round `approved`.
  - W5b: the admission human-consent rows.
  - Under strict exclusion these slices wait for the gate plan phase 02, which waits for its phase 01 and the Work
    batch.
- **Left to T6 free of the gate plan:** S0, S1, S1b, W1, W3a, W4, all `src/runner/dispatch`, `src/runner/execution`,
  `src/seat-binding`, `bin/fgos-runner.mjs`, the `src/setup` bodies, and every other `src/workflow` file. This
  includes the parts of the four named files outside the consent lines.
- **Recommended way out (needs the gate plan owner, lane WORK and AGENT-WF, to agree):**
  - T6 ports the consent guard as it is today into one Rust module, `packages/workflow/rust/src/admission/consent.rs`.
    It would hold the fold, the three refusals `consent-missing|consent-stale|consent-subject-unknown` and the
    round's `approved` read.
  - Gate-plan phase 02 then edits that one module to call `fgos-gate::require` directly. Its `src/gate/door.mjs`
    Node adapter for the Workflow caller, and its Node edits, are no longer needed (less Node, RUL104).
  - The phase-02 file list changes from four `src/workflow` files to one Rust module.
  - Otherwise, W2, W5a and W5b (and with them the peer and route retirement) are blocked behind an unscheduled plan.

### 5.4 State formats a Rust port must keep byte-compatible

Open cases started by the Node release must resume, close and inherit under the Rust one, and the reverse is
needed for rollback.

- `.fgos/workflow-runs/<caseId>/events.jsonl`:
  - one `JSON.stringify({seq, ts, type, payload})` line per event, `seq` contiguous, ISO `ts`, fsync per append
    (`store.mjs:148-170`);
  - a run id of the form `wf-run-<ms>-<8hex>` (`:64`);
  - a corrupt line fails closed, and only the `advance` holder removes an unterminated tail (`ledger.recovered`).
  - Key order inside payloads matters for digests; use `serde_json` `preserve_order` (or `fgos-canonical-json`
    where Node used it).
- **Digests:**
  - `guideSha256 = sha256(JSON.stringify(guide))` (`case-start.mjs:85`) depends on JS key order and number
    formatting; inherit compares it.
  - The subject digests (`ref-digests.mjs:55-105`) are `sha256:` + hex of `JSON.stringify([[path, hex], ...])`.
- **Bindings:**
  - `.fgos/workflow-runs/.bindings/<worktreeKey>.json`, a pending then committed record with `{caseId, generation, ...}`;
  - the sentinel `.root` contains `fgos workflow case bindings\n` (`case-bindings.mjs:23-48`);
  - the worktree key is the custody lease key (`worktreeKey`, addon).
- **Runtime files:**
  - `gate-answers/<step>.md` (`case_paths::gate_answer_file`) and `<step>.rounds/*.json` (exclusive create);
  - settle-pending files;
  - the detached advance log (`FGOS_WORKFLOW_ADVANCE_DETACHED`, `case-lock.mjs:15`, `PROGRESS_LINE_LIMIT` 300).
- **Lock:** `<runDir>/locks/advance.lock`, the holder-lock v3 path. The Rust side must use the same registry row so
  that Node and Rust holders exclude each other during a mixed rollback.
- **Legacy reads:** `legacy-ledger-read.mjs` (old `unit.complete`, step outcome `refused` -> `admission-refused`).
  Its own header says to delete it one release after landing; check before porting it.
- **Env contracts:** `CASE_ID_ENV` / `CASE_RESERVATION_ENV` (from `executionVocabulary`), and `currentDispatchDepth`
  (confined-worker refusal).
- **Contracts that retire:** `packages/execution/contracts/admission-peer/admission-peer.v1.json`.
- **Contracts to read before W1/W4:** `packages/execution/contracts/core-loops/records.v1.json` and any other
  contract that names Workflow fields.

### 5.5 Other notes

- The release must still ship `core/workflows/**` and `domains/*/workflows/**` as data. The Rust catalog reads them
  from the payload root (`loader.mjs:20-37`, `OWN_PAYLOAD_ROOT`). Confirm the release manifest stages them
  independently of `legacy-node`, so that T9 can delete the payload later.
- `case-gate.mjs` and the proposer start Units through `runUnitInHost`, which spawns a host per Unit. In Rust these
  become in-process engine calls, so a spawn and the peer round-trips disappear (a speed gain for skills that use
  `workflow start`).
- Session-host already reaches seat binding only through comments (`src/session-host/head-start.mjs`); no T2/T3
  coupling remains.
- `test/node-files-baseline.txt` and `packages/git/contracts/mutation-census.v1.json` (53 hashes of in-scope paths,
  `:1645ff`) must be regenerated in every deleting slice.

### Unresolved

Q1-Q4 above; the gate-plan agreement in §5.3; MAIL's re-measure for S1b; and whether
`legacy-ledger-read.mjs` is still needed.
