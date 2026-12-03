---
contract: plan-v1
title: "Tier 5 closes: settlement keeps what a run did, a unit's attempts end and fall back honestly, briefs carry their own domain, the executor family has one rule, a provider's quota reset is honoured, the engine stops gating on session verbs, the small one-door gaps close, and the tier-5 model rows say what the code is"
description: "Step 6, tier 5, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of the T5-execution components (execution-core, executor-model, seat-binding, dispatch-transport, run-result; agent-confinement goes to plan 261124-1853) that no other plan owns and that need no owner pick or live-only proof, re-checked on main 2026-12-04 at 1f6b803301. Admitted after tier 4 (261203-1159); no phase shares a file with an unfinished phase of another plan."
status: running
priority: P2
blockedBy:
  - 261203-1159-tier-4-run-supervisor-launch-gate-mailbox
base: da68779d38c2a43a35e0591d35537312fa92a93b
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-5.md
  - plans/standing-orders.md
  - plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md
  - p-2zlv4bmufu
  - p-x6xff73pgh
  - p-7hixnplas2
  - p-3ffeqh36dh
  - p-ppvhyiiwsq
  - p-3zreemu6m3
  - p-vub24ygqlv
  - p-menbgsmgoc
  - p-fjjefjpk22
  - p-ktnutm4m2f
  - p-zxtqzvrpy3
  - p-aotskcx4ys
  - p-7vhbq46shs
  - p-etfeqaaz3c
  - p-mvmu43qscr
  - p-ol7sca34qj
  - p-3kvwrih3jc
  - p-mxscp3uijh
  - p-51f4eb7e
  - p-kqs6fjalvh
  - p-gwjjyeb32l
created: 2026-12-04
footprint:
  - plans/261204-0028-tier-5-execution-seat-binding-executor-model/**
  - packages/execution/engine/src/settlement/pipeline.rs
  - packages/execution/engine/src/settlement/evidence.rs
  - packages/execution/rust/src/run_result/claim.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/src/unit_run/provider_limit.rs
  - packages/execution/engine/src/assignment_runner/legality.rs
  - packages/execution/engine/src/steps/settle_attempt.rs
  - packages/execution/engine/src/assignment/brief.rs
  - packages/execution/engine/src/assignment/builder.rs
  - packages/execution/engine/src/assignment_runner/execute.rs
  - packages/execution/engine/tests/assignment.rs
  - packages/execution/engine/tests/assignment_runner.rs
  - packages/execution/rust/src/explain.rs
  - packages/execution/rust/src/executor_model.rs
  - packages/execution/rust/src/executor_config.rs
  - packages/execution/contracts/executor-model.v1.json
  - packages/execution/rust/tests/golden_executor_model.rs
  - packages/execution/rust/tests/golden_bind.rs
  - docs/platform/runner/contracts/executor-model.md
  - packages/execution/engine/src/accounts/fault.rs
  - packages/execution/engine/src/accounts/state.rs
  - packages/agent-protocol/rust/src/direct/mod.rs
  - packages/agent-protocol/rust/tests/direct_vectors.rs
  - packages/execution/rust/src/decide.rs
  - packages/execution/rust/src/bind.rs
  - packages/execution/engine/tests/accounts.rs
  - packages/execution/rust/tests/golden_decide.rs
  - packages/execution/engine/src/transport_round/session_attempt.rs
  - packages/execution/engine/tests/transport_round.rs
  - apps/fgos/src/routing.rs
  - packages/component-authority/model/doors/**
  - packages/execution/rust/src/run_result/reader.rs
  - src/runner/dispatch/provider-credential-probe.mjs
  - test/runner/provider-credential-probe.test.mjs
  - src/session-host/head-request.mjs
  - test/session-host/head-request.test.mjs
  - packages/seat-binding/rust/Cargo.toml
  - Cargo.lock
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/component-authority/model/layers.yaml
  - docs/platform/runner/spec.md
  - docs/platform/seat-binding/spec.md
  - docs/platform/agent-coordination/spec.md
  - docs/platform/runner/contracts/routing-handoff.md
  - docs/platform/architecture-map.md
  - src/runner/dispatch/assignment-layout.mjs
  - plans/backlog/p-2zlv4bmufu-*.md
  - plans/backlog/p-x6xff73pgh-*.md
  - plans/backlog/p-7hixnplas2-*.md
  - plans/backlog/p-3ffeqh36dh-*.md
  - plans/backlog/p-ppvhyiiwsq-*.md
  - plans/backlog/p-3zreemu6m3-*.md
  - plans/backlog/p-vub24ygqlv-*.md
  - plans/backlog/p-menbgsmgoc-*.md
  - plans/backlog/p-fjjefjpk22-*.md
  - plans/backlog/p-ktnutm4m2f-*.md
  - plans/backlog/p-zxtqzvrpy3-*.md
  - plans/backlog/p-aotskcx4ys-*.md
  - plans/backlog/p-7vhbq46shs-*.md
  - plans/backlog/p-etfeqaaz3c-*.md
  - plans/backlog/p-mvmu43qscr-*.md
  - plans/backlog/p-ol7sca34qj-*.md
  - plans/backlog/p-3kvwrih3jc-*.md
  - plans/backlog/p-mxscp3uijh-*.md
  - plans/backlog/p-51f4eb7e-*.md
  - plans/backlog/p-kqs6fjalvh-*.md
  - plans/backlog/p-gwjjyeb32l-*.md
  - apps/fgos/src/wiring/dispatch_decide.rs
  - apps/fgos/src/wiring/seat_binding.rs
  - apps/fgos/src/wiring/execution_routes.rs
  - packages/execution/contracts/accounts/fault-classification.v1.json
  - apps/fgos/src/wiring/unit_run_host/session_attempt.rs
  - apps/fgos/src/main.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/mod.rs
  - src/session-host/head-start.mjs
  - src/native/execution-door.mjs
  - test/session-host/head-start.test.mjs
  - packages/execution/contracts/planning/resolve.json
  - packages/execution/engine/src/accounts/rotation.rs
  - apps/fgos/src/wiring/can_i.rs
  - packages/execution/contracts/execution-routes/execution-routes.v1.json
  - docs/platform/runner/contracts/unit-run-result.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/contracts/controller/launch.v1.json
  - packages/execution/contracts/transport-round/session-attempt.v1.json
  - apps/fgos/src/wiring/unit_run_host/accounts.rs
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/session-host/spec.md
  - test/architecture.test.mjs
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - test/runner/loop.test.mjs
  - test/runner/spawn-worker.test.mjs
  - test/runner/loop-worker-fixture.helper.mjs
lead: head:lead-forgent-261204-0028-tier-5-0470f
host: fg-server2-jdp2bv
---

# Tier 5 closes: honest settlement and fallback, one family rule, honoured quota resets, no session-verbs gate

This is step 6, tier 5, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-04,
with tier 4 (`261203-1159`) at its last phase. Tier 5 is the stack value `T5-execution`: `execution-core`,
`executor-model`, `seat-binding`, `dispatch-transport`, `run-result` and `agent-confinement` (`components.yaml`).

**Scope.** Every open backlog row whose fix site sits in those components, crossed with `scan-tier-5.md` and the
closing reports of tiers 2-4, and re-checked on main at `1f6b803301` (2026-12-04). A row's tier is its fix site, not
its `area`: four rows with area `runner` are fixed in execution-core (p-aotskcx4ys, p-3zreemu6m3, p-x6xff73pgh,
p-mvmu43qscr), and p-3kvwrih3jc sits in `src/session-host/head-request.mjs`, a T5 exception file. Tiers 2-4 handed
on p-2zlv4bmufu (tier 2 and tier 4), p-aotskcx4ys (tier 4's left-out table) and p-3kvwrih3jc (tier 2); tier 3 and
the late-rows plan handed nothing to tier 5. Option A of the standing order assigns no row to tier 5. Two rows are
done on main and close with evidence: p-kqs6fjalvh (`89e75d68aa`, tests `credentials.rs:1350,1404,1474`) and
p-gwjjyeb32l (H20 `6c5c6d9798`, H19 `62c74e0018`; the `src/convention` files read the shared contract the Rust crate
uses). Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-oqs75qwyco, p-dkkodseo63, p-or42hivv6m (node half), p-qdjkc4ltoe | agent-confinement; plan `261124-1853-confinement-to-rust` is their vehicle (its blockers are done). It is stale (base `cc78d4bf6f`, footprint names deleted files, phase 2 is now mostly a deletion) and needs a re-baseline before `ready`; the planner can do that next, so it runs as tier 5's second plan |
| p-x4qeqdvfl5, p-vukyn5cg3p | agent-confinement network and `/tmp` policy: the owner's design decision (both rows say so) |
| p-h2bwtllngz, p-lqjyc7umub, p-i2nsdjgwuz, p-sozeraj6zq (p-wrmq4pnasu merged in), p-bjmoxexuwi, p-nnbfsrxcss, p-oimxdmixfn | each names an owner pick (TEMPORARY owner rows, a check-vs-doctor choice, launch order, the head default, a routing change). RUL104: the closing report lists them for the owner with reason and benefit |
| p-zyxiffe2kh | its remainder contradicts a recorded safety choice (a stranded copy may hold the only good login, `doctor/confinement.rs:541`); owner pick |
| p-h4iivn52op (remainder) | the `max_tokens` bound is either the owner's `models.json` files or a pi launch flag that does not exist yet |
| p-ate7pcs23w, p-1837c4c7 (remainder), p-ufgicxjfij, p-v2x355vbgr, p-fgi5l7xhzn, p-4bkfiw7d3j, p-d2dc4f2e (remainder) | the code part is landed or the next step is a live run (a claude `--writes` pass, an agy session/probe/model list, a 20-run herdr check, a side-by-side decide/bind capture); live work for the supervisor, not a worker |
| p-c3a41d07 | overtaken for supervised homes by the attempt-owned v2 marker; the v1 path waits for an observed incident (the row's own condition) |
| p-xtwobjzl2i | the digest is computed in workflow (`case-admission-port.mjs`, T6); both halves meet in tier 6 |
| p-z5swnbvzm2 | git (T2, `packages/git/rust/src/sync.rs:379-460`): a late tier-2 row for the next late-rows plan |
| p-d3vxsgz6to | mostly `apps/fgos/src/wiring/dispatch_subs/probes.rs` and help (host-surface, T9) |
| p-2jadgugfkp | run-supervisor (T4); looks fixed by `f35cb010c2` and `cf0818ae22`, for tier 4's closing phase to check and close |
| p-ldgg5up76w, p-3jtwwzchjl | closed by tier 4 (phase 2 fixed them; phase 10 closes them) |
| p-c6au2dlxpt, p-gd3rm7rbvw, p-rk25cfw4ct, wf-physical, p-xzc4voe4zh | runner (T8) |
| stale plans `261114-2051` (landed 2026-11-15, never closed), `261020-2132`, `261019-0019`, `261019-2312` (landed by later work), `260930-0335` (its Node target is deleted; drop or re-baseline is the owner's), `261023-1619` (retired component); discussions citing the deleted `dispatch.mjs`; branches `delete-dead-node-execution-closure/p04`, `p07r`, `execution-read-door/parity-runner`, `stop-wake-never-fire/p06` | step-0 cleanup, the supervisor's (`cleanup-list.md`), with the evidence above |

## Outcome

1. **Settlement keeps what a run did.** `result.json` evidence carries `preExistingDirt`, so inherited edits marked
   `commit` are committed; a claim with a recoverable format fault (a raw newline in a string) is repaired by one
   bounded, logged rule instead of dropping the round (p-2zlv4bmufu, p-x6xff73pgh, p-7hixnplas2).
2. **A unit's attempts end and fall back honestly.** A run whose agent exited cleanly with a valid outbox result
   settles `done`, or names its concrete error; an executor that fails before the worker starts is re-bound to the
   next pool member in the same run; a fallback after a not-started attempt records the binding `executeAssignment`
   recomputes; an output-limit stop settles with the limit named as its cause (p-3ffeqh36dh, p-ppvhyiiwsq,
   p-3zreemu6m3, p-vub24ygqlv).
3. **Briefs carry their own domain.** The claim instructions render once; the brief builder and the runner take the
   domain and capability from their caller and refuse by name when absent, never defaulting to `coding` or
   `code:implement` (p-menbgsmgoc, scan DF1).
4. **The executor family has one rule.** `dispatch explain` reads the family the way `bind` does; a command given as
   a path reduces to its program (`/usr/bin/codex` is `openai`) and the contract's `knownDefect` goes; the
   mounted-default fallback accepts only the mounted entry's own invocation id (p-fjjefjpk22, p-ktnutm4m2f,
   p-zxtqzvrpy3).
5. **A provider's quota reset is honoured.** A quota stop that names a reset time quarantines the account until that
   time (bounded at 7 days, the longest provider quota window seen); Gemini's `RESOURCE_EXHAUSTED` reset wording is
   parsed; `decide` and `bind` stop answering an executor whose every account is quarantined (p-aotskcx4ys).
6. **The engine stops gating on session verbs.** The execution engine neither writes nor gates on `session.verbs`;
   `fgos can-i` outside a head gives a real answer; the door rows carry no allowance line; the transport-round
   handover test no longer times wall-clock under load (p-7vhbq46shs, p-etfeqaaz3c).
7. **The small one-door gaps close.** The run-record reader is size-capped under the doctor's 5 s timeout; the
   credential probe finds executables through `findExecutableOnPath`; `fgos run --writes` accepts a literal path a
   footprint glob covers; seat-binding drops its unused `fgos-host-runtime` dependency (p-mvmu43qscr, p-ol7sca34qj,
   p-3kvwrih3jc, p-mxscp3uijh).
8. **Tier-5 model rows and specs say what the code is.** The executor-model and runner specs stop calling live Node
   retired (DF2); agent-confinement's paths name its code; `src/runner/` is no longer owned twice; run-result's paths
   cover the claim parsing it owns; `T5-execution` names its six components; `contracts.yaml` drops its six stale
   tier-5 notes; the seat-binding and agent-coordination specs match main; CTR006 has a version token and is no
   longer `designed`; tier 4's stale layout pointers are fixed (G1-G8, p-51f4eb7e).

## Acceptance criteria

1. [core] A `tests/settlement.rs` case shows `preExistingDirt` in the settled `result.json` and a `tests/unit_run.rs`
   case (without hand-injecting the key) shows inherited `commit` edits committed; a claim with a raw newline is
   repaired, the repair logged in evidence, and the round kept; `cargo test -p fgos-execution-engine -p
   fgos-execution` passes.
2. [core] `tests/unit_run.rs` holds: a clean exit with a valid outbox settles `done` (regression from the row's run
   directory, shape only); a pool member that fails to start is followed by the next member in the same run with both
   attempts recorded; a fallback after `not-started` passes `legality.rs`; and `tests/settlement.rs` shows an
   `output-limit` stop settled with a coded cause naming the limit; `cargo test -p fgos-execution-engine` passes.
3. [core] `rg -n 'unwrap_or\("coding"\)|unwrap_or\("code:implement"\)' packages/execution/engine/src` finds nothing;
   a brief renders the claim instructions once (brief vectors); `cargo test -p fgos-execution-engine` passes.
4. [core] `executor-model.v1.json` has no `knownDefect`; golden tests show explain and bind agree on a path command's
   family and that a foreign invocation id is refused under the mounted default; `cargo test -p fgos-execution`
   passes.
5. [core] A fixture replaying a `RESOURCE_EXHAUSTED` stop with a multi-day reset quarantines the account until that
   reset (`tests/accounts.rs`), a reset beyond 7 days is cut to 7 days, and `decide` answers no executor whose
   accounts are all quarantined (`golden_decide.rs`); `cargo test -p fgos-execution-engine -p fgos-execution -p
   fgos-agent-protocol` passes.
6. [core] `rg -n 'verbs' packages/execution/engine/src/transport_round/session_attempt.rs` finds no write or gate;
   `fgos can-i` run outside a head answers from the permission table (a test in `apps/fgos`); the rg check of the
   door rows finds no allowance line; the handover test asserts order, not elapsed time; `cargo test -p
   fgos-execution-engine -p fgos` passes.
7. [core] `reader.rs` refuses a run record over its cap with a named reason (in-file test); `rg -n "split\(':'\)|PATH"
   src/runner/dispatch/provider-credential-probe.mjs` shows no hand walk; `test/session-host/head-request.test.mjs`
   proves a glob-covered literal accepted and an outside path refused; `packages/seat-binding/rust/Cargo.toml` has
   no `fgos-host-runtime`; `node --test test/runner/provider-credential-probe.test.mjs test/session-host/` and `cargo
   test -p fgos-seat-binding -p fgos-execution` pass.
8. [core] `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs` passes; `contracts.yaml` has no
   "path prefix did not cover" note under `packages/execution/contracts/` or `packages/seat-binding/contracts/`;
   `rg -n 'retired' docs/platform/runner/contracts/executor-model.md` names no live Node file; `layers.yaml`
   `T5-execution` names the six components.
9. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report;
   p-mxscp3uijh closes with its Done-when re-scoped (fgos-execution now depends on host-runtime directly,
   `packages/execution/rust/Cargo.toml:12`, so "no tokio" is out of this row's reach). `npm test` and `cargo test
   --workspace` are green on the merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. New code is Rust; `test/node-files-baseline.txt` only shrinks.
- Moving `seat_resolver` out of execution-core (G7): phase 8 records whether it ranks; a move is its own row.
- Changing which executor serves a capability: phase 5 skips fully quarantined executors only.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `preExistingDirt` in result evidence | execution-core | survivor: `settlement/pipeline.rs` result builder; `commit_pins` reads it as today |
| Claim repair rule | run-result | survivor: the claim reader in `run_result/claim.rs`; bounded to control characters inside JSON strings, logged in evidence; the stored bytes stay untouched |
| Re-bind after a start failure | execution-core | survivor: the walk in `unit_run/provider_limit.rs`; no second walk |
| Coded output-limit cause | execution-core | survivor: `raw_result_of` in `settle_attempt.rs` |
| Family of a path command | executor-model | survivor: `executor_family`; retired: explain's own `family_of(.., None)` |
| Quota reset window | execution-core | survivor: `accounts/fault.rs`; `MAX_QUOTA_QUARANTINE_MS` becomes 7 days (it came from the 11-19 port `4372c6fe0e`, not an owner decision) |
| Quarantine-aware decide | execution-core | survivor: the account state overlay `decide` already reads for readiness |
| `can-i` outside a head | host-surface | survivor: the permission table read the head path uses; the forwarder is not involved |
| Run-record size cap | run-result | survivor: the unit-summary reader's cap rule (1 MiB) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Settlement keeps what a run did](phase-01-settlement-keeps-what-a-run-did.md) | - | packages/execution/engine/src/settlement/pipeline.rs, packages/execution/engine/src/settlement/evidence.rs, packages/execution/rust/src/run_result/claim.rs, packages/execution/engine/tests/settlement.rs, packages/execution/engine/tests/unit_run.rs | 1 | done |
| 2 | [A unit's attempts end and fall back honestly](phase-02-attempts-end-and-fall-back-honestly.md) | 1 | packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/src/unit_run/provider_limit.rs, packages/execution/engine/src/assignment_runner/legality.rs, packages/execution/engine/src/steps/settle_attempt.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/tests/settlement.rs, `packages/execution/engine/src/accounts/rotation.rs` | 2 | done |
| 3 | [Briefs carry their own domain](phase-03-briefs-carry-their-own-domain.md) | - | packages/execution/engine/src/assignment/brief.rs, packages/execution/engine/src/assignment/builder.rs, packages/execution/engine/src/assignment_runner/execute.rs, packages/execution/engine/tests/assignment.rs, packages/execution/engine/tests/assignment_runner.rs | 1 | done |
| 4 | [The executor family has one rule](phase-04-executor-family-one-rule.md) | - | packages/execution/rust/src/explain.rs, packages/execution/rust/src/executor_model.rs, packages/execution/rust/src/executor_config.rs, packages/execution/contracts/executor-model.v1.json, packages/execution/rust/tests/golden_executor_model.rs, packages/execution/rust/tests/golden_bind.rs, docs/platform/runner/contracts/executor-model.md, `packages/execution/contracts/planning/resolve.json` | 1 | done |
| 5 | [A provider's quota reset is honoured](phase-05-quota-reset-honoured.md) | - | packages/execution/engine/src/accounts/fault.rs, packages/execution/engine/src/accounts/state.rs, packages/agent-protocol/rust/src/direct/mod.rs, packages/agent-protocol/rust/tests/direct_vectors.rs, packages/execution/rust/src/decide.rs, packages/execution/rust/src/bind.rs, packages/execution/engine/tests/accounts.rs, packages/execution/rust/tests/golden_decide.rs, `apps/fgos/src/wiring/dispatch_decide.rs`, `apps/fgos/src/wiring/seat_binding.rs`, `apps/fgos/src/wiring/execution_routes.rs`, `packages/execution/contracts/accounts/fault-classification.v1.json` | 1 | done |
| 6 | [The engine stops gating on session verbs](phase-06-no-session-verbs-gate.md) | 5 | packages/execution/engine/src/transport_round/session_attempt.rs, packages/execution/engine/tests/transport_round.rs, apps/fgos/src/routing.rs, packages/component-authority/model/doors/**, `apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, `apps/fgos/src/main.rs`, `apps/fgos/src/cli_projector.rs`, `apps/fgos/src/wiring/mod.rs`, `src/session-host/head-start.mjs`, `src/native/execution-door.mjs`, `test/session-host/head-start.test.mjs`, `apps/fgos/src/wiring/can_i.rs`, `apps/fgos/src/wiring/execution_routes.rs`, `packages/execution/contracts/execution-routes/execution-routes.v1.json`, `packages/execution/engine/src/accounts/state.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`, `packages/run-supervisor/rust/src/controller/launch.rs`, `packages/run-supervisor/contracts/controller/launch.v1.json`, `packages/execution/contracts/transport-round/session-attempt.v1.json`, `apps/fgos/src/wiring/unit_run_host/accounts.rs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json`, `test/architecture.test.mjs` | 2 | done |
| 7 | [The small one-door gaps close](phase-07-small-one-door-gaps.md) | - | packages/execution/rust/src/run_result/reader.rs, src/runner/dispatch/provider-credential-probe.mjs, test/runner/provider-credential-probe.test.mjs, src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, packages/seat-binding/rust/Cargo.toml, Cargo.lock | 1 | done |
| 8 | [Tier-5 model rows and specs](phase-08-model-rows-and-specs.md) | 1, 2, 3, 4, 5, 6, 7 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/component-authority/model/layers.yaml, docs/platform/runner/spec.md, docs/platform/runner/contracts/executor-model.md, docs/platform/seat-binding/spec.md, docs/platform/agent-coordination/spec.md, docs/platform/runner/contracts/routing-handoff.md, docs/platform/architecture-map.md, src/runner/dispatch/assignment-layout.mjs, `docs/platform/runner/contracts/unit-run-result.md`, `docs/platform/session-host/spec.md`, `docs/platform/component-boundary.md`, `docs/platform/README.md` | 3 | draft |
| 9 | [Integrate, gate, close the rows](phase-09-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8 | plans/261204-0028-tier-5-execution-seat-binding-executor-model/reports/**, plans/backlog/p-2zlv4bmufu-*.md, plans/backlog/p-x6xff73pgh-*.md, plans/backlog/p-7hixnplas2-*.md, plans/backlog/p-3ffeqh36dh-*.md, plans/backlog/p-ppvhyiiwsq-*.md, plans/backlog/p-3zreemu6m3-*.md, plans/backlog/p-vub24ygqlv-*.md, plans/backlog/p-menbgsmgoc-*.md, plans/backlog/p-fjjefjpk22-*.md, plans/backlog/p-ktnutm4m2f-*.md, plans/backlog/p-zxtqzvrpy3-*.md, plans/backlog/p-aotskcx4ys-*.md, plans/backlog/p-7vhbq46shs-*.md, plans/backlog/p-etfeqaaz3c-*.md, plans/backlog/p-mvmu43qscr-*.md, plans/backlog/p-ol7sca34qj-*.md, plans/backlog/p-3kvwrih3jc-*.md, plans/backlog/p-mxscp3uijh-*.md, plans/backlog/p-51f4eb7e-*.md, plans/backlog/p-kqs6fjalvh-*.md, plans/backlog/p-gwjjyeb32l-*.md, `test/runner/loop.test.mjs`, `test/runner/spawn-worker.test.mjs`, `test/runner/loop-worker-fixture.helper.mjs` | 4 | draft |

Wave 1 phases (1, 3, 4, 5, 7) share no file and may run at once. Phase 6 follows phase 5: paying its door-row allowances routes head-start's bind and account-overlay reads through new execution route ops, in `execution_routes.rs` and `accounts/state.rs`, which phase 5 also changes (widened for criterion 6, 2026-12-04). Phase 2 follows phase 1 (both write
`tests/unit_run.rs` and `tests/settlement.rs`, and phase 1's evidence fix is what phase 2's end-to-end cases read).
Phase 8 follows the code phases (it rewrites `executor-model.md` after phase 4 and describes the final code). Waves
state only what may run together; the lead starts no more phases at once than the machine's capacity allows (one
release gate per machine). Capabilities: phases 1-8 `code:implement`, phase 9 `code:test`.

**Dependence on tier 4.** `blockedBy` tier 4 so this plan takes tier 4's slot once it is `done` (D4: tier 4 is
checked before tier 5 starts). No phase shares a file with tier 4's only open phase (10: its reports and rows) or
with any open phase of the late-rows plan `261203-1922` (phase 7: the event-store bench and spec; phase 8: its
reports and rows). Tier 4 already changed tier-5 files that are landed (`assignment_layout.rs` moved,
`src/runner/dispatch/confinement/*`, `components.yaml`, `runner/spec.md`); this plan starts from that state. No
phase holds, so there are no Hold lines.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-0028-tier-5-execution-seat-binding-executor-model`
and `fgos resource-check --plan plans/261204-0028-tier-5-execution-seat-binding-executor-model`.

Prior art reused: the dirt takeover of `c7aa49a7eb`; the 402 walk of plan `261201-1536`; the bind path's
`executor_family`; the reset-hint parser in `agent-protocol` `direct/mod.rs`; the account state overlay; the head
path's permission-table read; the unit-summary reader's cap; `findExecutableOnPath`; the footprint glob matcher of
`fgos-write-scope`. Missing and added: one bounded claim repair rule.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, no `protectedConfigPaths` key, no new component. Phase 6 makes
`can-i` answer outside a head from the same permission table; it reads, never widens. Phase 5 changes an internal
constant that came from a port, not from an owner decision, and stays bounded. Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. Each phase is internal code with no state outside the
repository, so the reverse path is a revert of its merge.

## Owner questions

None asked here. The closing report lists for the owner, with reason and benefit (RUL104): p-h2bwtllngz,
p-lqjyc7umub, p-i2nsdjgwuz, p-sozeraj6zq, p-bjmoxexuwi, p-nnbfsrxcss, p-oimxdmixfn, p-zyxiffe2kh, p-x4qeqdvfl5,
p-vukyn5cg3p, the p-h4iivn52op remainder, and the drop-or-re-baseline of plan `260930-0335`.

## Risks and rollback

- **Committing inherited edits commits something unwanted.** Only edits the takeover already marked `commit` (in the
  unit's own scope, `c7aa49a7eb`) are committed; others stay as today.
- **A claim repair hides a real fault.** The rule covers control characters inside JSON strings only, is logged in
  evidence, and anything else still refuses the round.
- **A longer quarantine idles an account the provider has already freed.** The window ends at the provider's own
  reset, bounded at 7 days; the existing probe can lift it early.
- **Refusing a missing domain breaks a caller.** Phase 3 lists every caller first; a caller that cannot supply one is
  fixed in the same phase or the lead widens it.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
