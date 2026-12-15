---
contract: plan-v1
title: "HARDEN next round: harden every layer still in Node with the HARDEN per-layer loop, Work last"
status: draft
priority: P1
blockedBy:
  - 261121-2110-component-authority-doors
  - 261122-2108-delete-dead-node-execution-closure
base: 74d843425c42e9e361b11d35f8459b65debba8d1
footprint:
  - plans/261124-1026-harden-next-round/**
  - src/**
  - bin/**
  - scripts/**
  - test/**
  - apps/fgos/**
  - apps/fgos-gateway/**
  - packages/**
  - herdr-dashboard/**
  - core/**
  - domains/coding/**
  - docs/platform/**
  - docs/how-to/**
  - .githooks/pre-commit
  - .claude/agents/**
  - Cargo.toml
  - Cargo.lock
  - package.json
  - changelog.d/**
  - .fgos/config.yaml
  - .github/workflows/release-assets.yml
source:
  - plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md
  - p-2qle2tjflb
  - p-vwpnx4gpow
  - p-gikx34d7bh
created: 2026-11-24
---

# HARDEN next round

## Revision 2026-12-14 (why this plan changed shape)

The plan was a skeleton: one phase per layer, each running the HARDEN loop and opening its own sub-plan, with a
council and one owner ask per layer. On 2026-12-14 the owner asked for the plan to be finished, not only planned, on
this branch, without the usual ceremony, and for agents to decide inside the approved goal. Phase 0 then ran
(`reports/phase-00-recount.md` and the five inventory reports beside it) and every layer turned out to be concrete
enough to cut into one-session phases now. So:

- **No sub-plans.** Each layer's implementation phases sit in this plan's table. A sub-plan per layer would add five
  plan cycles (write, validate, admit) and five more sets of shared-file waves for no information phase 0 lacks.
- **Council and owner ask become a decision record.** Each layer's first phase writes the target shape and the
  decisions of `reports/phase-00-recount.md` §6 into the area spec's decision history (ids from
  `fgos identity mint d-adr`). Only the three questions below depend on owner intent; each has a default.
- **Steps 7–8 of the loop (land, activate, doctor, smoke, re-measure on the activated release)** belong to the land
  machine fg-server2. They are `[core][live-proof: fg-server2]` criteria and never hold a phase.
- **The gate door plan** `261030-1029-harden-gate-door-two-levels` is being built on branch
  `plan/gate-door-two-levels` (revised there at `d603b6d2b6`: component `human-gate`, verb `fgos gate`, a Node adapter
  `src/native/human-gate-door.mjs` this plan retires in 5f/5o). It owns the gate logic (`src/state/gate-bypass.mjs`,
  `src/intake/{risk-keywords,classify}.mjs`, `src/evolve/iron-law.mjs`, `src/runner/iron-law-gate.mjs`, the
  `gate-check`/`gate-approve` routes, Workflow human consent in `src/workflow/case-{admission,projection,verbs,runtime}.mjs`,
  merge consent at `fgos approve`) and rewrites gate text in skills and gateway endpoints.
  **Park rule:** a phase is `parked` (`lifts: 261030-1029-harden-gate-door-two-levels`) when it rewrites the same logic,
  text or endpoint the gate plan rewrites, deletes a file the gate plan edits, or depends on such a phase. A shared
  registry or list edited line by line (`bin/fgos.mjs` arms, `command-registry.mjs` entries, the route JSON, the Node
  files baseline, `components.yaml`, `test/**` imports) does not park a phase: whichever lands second rebases its own
  lines. Under this rule 4a (rewrites the registry format), 5a, 5b and every phase from 3e on are parked. The gate plan
  is not added to `blockedBy`, which would hold the whole plan, including the session and supervision layers the owner
  said go first.
- **Order.** D8/D17 ordered the layers T2–T3 → T8 → T6 → T9 → T7 so that each council saw the layer below closed. With
  councils replaced by decision records, the table encodes the real dependencies instead: the T9 phases and the T6
  phases that touch neither gate files nor an unfinished lower layer run now, in the serial waves the shared files
  force; T7's deletions stay last.

Every decision of `plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md` §4 (D1, D6–D27) is kept except the
council form of D7 (above). §6 of the discussion holds the original frame; phase 0's reports supersede its counts.

## Outcome

When the last phase closes:

- every unfinished layer (T2–T3 session, T8 supervision, T6 Workflow, T9 host/surface/packaging/report, T7 Work) has
  its target shape (authority, contracts and ports, one door per job, Rust/Node boundary, delete list) written into
  its component spec and the component-authority model (D7, D14);
- the old Work store and its verbs are deleted, not ported (decision 78, `reports/phase-00-recount.md` D-R2); the
  jobs living in its files that are not Work (knowledge registry, decision-question check, worker-slot ceiling,
  main-checkout reset) have a Rust owner;
- no Node logic is left: no `legacy-cli` route, no `src/` or `bin/` `.mjs` file, no Node requirement in the release
  manifest, no `node-addon` crate;
- program steps S6b and S7 of `261114-2051` are delivered as phases 3a–3k and 5a–5r here (D18).

## Acceptance criteria

Per layer (the HARDEN close conditions, D7, D11), recorded in that layer's close report under `reports/`
(phases 1h, 2, 3k, 4h, 5r):

1. [core] A before/after table (`reports/phase-00-recount.md` §1 vs the close) for the layer's Node files, routes,
   door rows and doctor rows, measured on the branch.
2. [core] No High-or-above finding of the layer left unreproduced or unowned.
3. [core] Net Δ ≤ 0 over Node + Rust + tests for the layer's commits, or each increase names the deletion that pays
   for it (`git diff --shortstat <first>^..<last>` per language, in the close report).
4. [core] `npm test` and `cargo test --workspace` show no new red against trunk at the branch point, run from the
   worktree (`npm test`; `cargo test --workspace`); the close report names any trunk red it saw.
5. [core][live-proof: fg-server2] `fgos doctor` and the smoke run are green on the activated release after the land;
   doctor wall time at or below 12 s (HARDEN H2); p50/p95 cold and warm of each owned route before and after, on the
   same machine and load class (DISCUSSION.md §6 baseline), measured by fg-server2 after it lands the branch.

For the program (phase 5r):

6. [core] Every door row whose `retiredBy` names S6b or S7 is closed (D21): its Node entries are gone and, for a
   lasting door (`reports/phase-00-recount.md` §4, "keep"), the row stays with a `retiredBy` that names no step.
   Proof: `grep -lE '^retiredBy:.*\b(S7|S6b)\b' packages/component-authority/model/doors/*.yaml` prints nothing,
   none of those jobs remains in `NAMED_DOOR_DEBT` (`test/architecture.test.mjs`), and
   `grep -cE 'bridge:S(6b|7)' packages/distribution/contracts/doctor-registry.v1.json` prints 0 (14 at `base`).
7. [core] `grep -c '"legacy-cli"' packages/host-runtime/contracts/command-routes.json` prints 0 (55 at `base`).
8. [core] `git ls-files 'src/*.mjs' 'bin/*.mjs'` prints nothing (249 files, 62,071 lines at `base`).
9. [core] Every HARDEN carry-over of the discussion's §3 (H1–H7, C5) is closed, or declined by the owner, each with
   its source, in `reports/program-close.md` (state at `base` and the declines put to the owner: `reports/phase-00-recount.md`
   §5 and Q-F).
10. [core] Every door row names exactly one owner first, none points to a closed plan or a report, and the guard is
    green: `grep -h '^retiredBy' packages/component-authority/model/doors/*.yaml | grep -vE '^retiredBy: "?(p-[a-z0-9]{10}|[0-9]{6}-[0-9]{4}-[a-z0-9-]+#|S6b|S7)'`
    and `grep -hE '^retiredBy:.*(261121-2110|reports/)' packages/component-authority/model/doors/*.yaml` print
    nothing, and `test/architecture.test.mjs` passes through the one-file test door
    (`node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" test/architecture.test.mjs`;
    plain `node --test` cannot load the host and addon). Held at `base` (phase 0).
11. [core][live-proof: fg-server2] The release built from the branch installs and runs on a machine with no Node on
    PATH: `fgos --version`, `fgos doctor`, `fgos backlog query ready` succeed after `fgos release stage` and
    activation.

## Non-goals

- The domain-agnostic item component (D19): done in `261125-2137`.
- Re-running T0, T1, T4 and T5: HARDEN closed them; their Node facades are deleted with their last caller (D1).
- The gate door itself: plan `261030-1029-harden-gate-door-two-levels`. Phases here leave its files to it and build
  on what it lands; where this plan deletes a caller of a gate file, the gate file goes with the gate plan's work.
- New design work of set B `261205-1429` and set C `261205-2218` (workflow chaining, pull order). This plan absorbs
  only their deletion of frozen Work code (D-R3).
- New features or verbs (RUL104). Proposed additions go in the close reports' owner-ideas section.
- Landing, release staging and activation: fg-server2.

## Authority map

Checked with `fgos authority locate` on 2026-12-14. Every new module goes into a crate or wiring directory a model row
already owns; one existing row gains a path.

| New thing | Model row | Note |
|---|---|---|
| Delete-guard verdict and native hook kind | `git` | `packages/git/rust/src/delete_guard.rs`; wiring `apps/fgos/src/wiring/delete_guard_hook.rs`; `git.owns` gains "main-checkout mass-delete verdict" (1a) |
| Commit beacon writer | `holder-lock` | split of `status.rs` into `beacon.rs`, one op on the existing internal lock route; survivor: `holder-lock`; retired: `src/runner/main-checkout-activity.mjs` (overlaps the Node writer) |
| `main-checkout-reset` native | `git` | wiring over `restore.rs` SafeRestore; retired: `src/runner/main-checkout-reset-guard.mjs` |
| Head start/stop/list/rotate and relay verbs native | `session-host`, `run-supervisor`, `session-rotation` | survivor: `session-host`; retired: `src/session-host/*.mjs`, `src/session-rotation/*.mjs`, the `exec_payload` bridge in `head_request.rs` (overlaps) |
| Workflow crate `packages/workflow/rust` (`fgos-workflow`) | `workflow` | a path added to the existing row (3a); spec N14 superseded; survivor: `workflow`; retired: `src/workflow/**` (overlaps) |
| Workflow doctor rows in Rust | `packaging-distribution` | `apps/fgos/src/wiring/doctor/workflow.rs`; owners `rust:workflow`, `rust:execution` |
| Verb manifest as checked-in data | `host-runtime` | survivor: `host-runtime` (`command-{manifest,routes}.json`); retired: `src/cli/command-registry.mjs` projection, `scripts/export-command-selectors.mjs` (overlaps) |
| `plan-lint` native | `execution-core` | `packages/execution/rust/src/plan_lint.rs`; retired: `src/report/plan-lint*.mjs` |
| Knowledge registry fold and writers | `learning-docs-registry`, `documentation` | `packages/documentation/rust/src/knowledge/`; survivor: `learning-docs-registry`; retired: `src/state/knowledge-registry.mjs` (overlaps) |
| Decision-question free-text check and hook | `questions` | `packages/questions/rust/src/free_text.rs`; retired: `src/state/decision-question.mjs` |
| Worker-slot ceiling doctor row | `supervision` | reuses `required_capacity`; retired: its Node body in `src/setup/registrations.mjs` |
| Old Work store, its verbs and runner engine | `work-item`, `runner` | deleted, not ported (D-R2); survivor: `work-item`; retired: `src/state/**`, `src/intake/**`, `src/verbs/**`, `src/runner/**` (overlaps) |
| Release manifest without Node; payload renamed to content | `packaging-distribution`, `host-runtime` | schema version bump; `legacyNode`, `nativeAddon`, `requires.node` read as optional for one release; survivor: `host-runtime`; retired: `packages/execution/node-addon` (overlaps) |

## Phases

Size column of each phase file: agent sessions (one session ≈ one focused leader run with its tests). Footprints name
the files each phase writes; the files `land.regenerate` rebuilds (`command-routes.json` and `command-manifest.json`
until 4a, the git mutation census, the skill renders) are regenerated at land and listed only where a phase is their
source. Every phase that deletes a Node file writes `test/node-files-baseline.txt`, so those phases are serial; a
phase that only adds Rust or text shares a wave with one of them.

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 0 | [Recount, triage, one-door map; step 0 door-row owners](phase-00-recount-triage-door-map.md) | - | plans/261124-1026-harden-next-round/reports/phase-00-recount.md, plans/261124-1026-harden-next-round/reports/phase-00-inventory-t2t3-t8.md, plans/261124-1026-harden-next-round/reports/phase-00-inventory-t6.md, plans/261124-1026-harden-next-round/reports/phase-00-inventory-t9.md, plans/261124-1026-harden-next-round/reports/phase-00-inventory-t7-work-state.md, plans/261124-1026-harden-next-round/reports/phase-00-inventory-t7-runner.md | 1 | done |
| 1a | [Session layer decision record and model rows](phase-01a-session-decision-record.md) | 0 | docs/platform/session-host/spec.md, docs/platform/git/spec.md, docs/platform/packaging-distribution/spec.md, packages/component-authority/model/components.yaml | 2 | done |
| 2 | [T8 supervision: inline plan sections into the plan check](phase-02-t8-plan-sections-inline.md) | 0 | scripts/plan-contract-check.mjs, src/portfolio/, test/node-files-baseline.txt, plans/261124-1026-harden-next-round/reports/phase-02-close.md, packages/component-authority/model/components.yaml, packages/git/contracts/mutation-census.v1.json | 2 | done |
| 5a | [Skills, docs and CI off the Work verbs](phase-05a-skills-docs-off-work-verbs.md) | 0 | core/skills/fgos-routing/, core/skills/fgos-clarifying/, core/skills/_shared/write-door.md, core/skills/_shared/catchup-self-recovery.md, core/task-specs/, domains/coding/skills/, domains/coding/task-specs/, docs/how-to/measure-a-real-case.md, scripts/ci-external-consumer.sh, scripts/ci-external-consumer.ps1, scripts/herdr-cockpit-notify.mjs, test/skills/, docs/platform/work-state/spec.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, scripts/git/p-release-checks.sh, scripts/test-proof-inventory.mjs, scripts/measure-verify-cost.mjs, core/skills/fgos-run/, core/skills/fgos-secretary/, core/skills/fgos-lock-fence/, core/skills/fgos-cook/, core/skills/_shared/coding-worker-contract.md, core/skills/_shared/owner-communication.md, core/skills/_shared/citation-format.md, scripts/check-decision-codes.baseline.json, scripts/check-decision-citation-drift.baseline.json | 2 | done |
| 1b | [Delete guard native](phase-01b-delete-guard-native.md) | 1a | packages/git/rust/src/delete_guard.rs, packages/git/rust/src/lib.rs, packages/git/rust/tests/delete_guard.rs, packages/git/contracts/delete-guard-vectors.v1.json, apps/fgos/src/wiring/delete_guard_hook.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/delete_guard_hook.rs, src/git/main-checkout-delete-guard.mjs, scripts/main-checkout-delete-guard-hook.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, test/git/main-checkout-delete-guard.test.mjs, test/scripts/main-checkout-delete-guard-hook.test.mjs, packages/component-authority/model/doors/delete-guard-keyword-list.yaml, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-1b.md, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs, apps/fgos/src/routing.rs, test/rust-host/command-routes.test.mjs, packages/component-authority/model/doors/parse-cli-arguments.yaml, packages/distribution/contracts/delete-guard-prefilter.v1.json, docs/platform/packaging-distribution/spec.md, packages/git/contracts/mutation-census.v1.json | 3 | done |
| 3a | [Workflow decision record, model path and crate skeleton](phase-03a-workflow-decision-and-crate.md) | 0 | docs/platform/workflow/spec.md, packages/workflow/rust/Cargo.toml, packages/workflow/rust/src/lib.rs, Cargo.toml, Cargo.lock, packages/component-authority/model/components.yaml, packages/component-authority/model/doors/list-run-directories.yaml | 3 | done |
| 5b | [Gateway and herdr dashboard off the Work verbs](phase-05b-gateway-off-work-verbs.md) | 0 | apps/fgos-gateway/, packages/herdr-fgos-common/rust/src/fgos.rs, herdr-dashboard/, changelog.d/261214-2000-harden-5b.md, docs/platform/herdr-web-dashboard/spec.md, docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml, docs/platform/herdr-web-dashboard/contracts/gateway-readiness.md | 3 | done |
| 1c | [Commit beacon in holder-lock](phase-01c-commit-beacon-holder-lock.md) | 1b | packages/holder-lock/rust/src/beacon.rs, packages/holder-lock/rust/src/status.rs, packages/holder-lock/rust/src/route.rs, packages/holder-lock/rust/tests/beacon.rs, packages/holder-lock/contracts/internal-route.lock-fd.v1.json, packages/holder-lock/rust/src/lib.rs, packages/holder-lock/rust/Cargo.toml, Cargo.lock, packages/holder-lock/contracts/main-checkout-activity.v1.json, packages/component-authority/model/doors/main-checkout-activity-beacon.yaml, docs/platform/holder-lock/spec.md, apps/fgos/tests/internal_lock_routes.rs | 4 | done |
| 3c | [Workflow definition kernel in Rust](phase-03c-workflow-definition-kernel.md) | 3a | packages/workflow/rust/src/definition/, packages/workflow/rust/tests/definition.rs, packages/workflow/contracts/definition/ | 4 | done |
| 5j | [Knowledge registry fold in the documentation crate](phase-05j-knowledge-registry-rust.md) | 0 | packages/documentation/rust/src/knowledge/, packages/documentation/rust/tests/knowledge.rs, packages/documentation/contracts/knowledge-vectors.v1.json | 4 | done |
| 1d | [main-checkout-reset native](phase-01d-main-checkout-reset-native.md) | 1c | apps/fgos/src/wiring/main_checkout_reset.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/main_checkout_reset.rs, src/runner/main-checkout-reset-guard.mjs, test/runner/main-checkout-reset-guard.test.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, test/architecture.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-1d.md, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json | 5 | done |
| 4f | [Store entry names in Rust; door rows relabelled](phase-04f-store-entry-names-and-relabels.md) | 0 | packages/distribution/rust/src/store.rs, packages/distribution/rust/src/uninstall.rs, packages/distribution/rust/tests/store_entry_names.rs, packages/component-authority/model/doors/no-node-from-native-packaging.yaml, packages/component-authority/model/doors/node-rows-bridge.yaml, packages/component-authority/model/doors/process-control-signal.yaml, packages/component-authority/model/doors/process-facts-proc.yaml, packages/component-authority/model/doors/canonical-json-bytes.yaml, packages/component-authority/model/doors/classify-a-failed-event-store-child.yaml, packages/component-authority/model/doors/release-source-payload-selection.yaml, packages/component-authority/model/doors/shell-rc-fgos-lines.yaml, packages/component-authority/model/doors/locate-and-read-a-project-config-file.yaml, packages/component-authority/model/doors/retired-node-s5-hook-script.yaml, packages/component-authority/model/doors/capability-rows-hold-jobs-and-tool-abilities.yaml | 5 | done |
| 1e | [Head-socket relay verbs native](phase-01e-head-relay-verbs-native.md) | 1d | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/route.rs, packages/run-supervisor/rust/tests/, packages/run-supervisor/contracts/head-request.v1.json, src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, test/node-files-baseline.txt, test/suite-baseline.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs, packages/run-supervisor/contracts/head-request-refusals.v1.json | 6 | done |
| 1f | [Head start, stop and list native](phase-01f-head-start-stop-list-native.md) | 1e | apps/fgos/src/wiring/head_session/, apps/fgos/src/wiring/mod.rs, apps/fgos/src/routing.rs, apps/fgos/tests/head_session.rs, packages/session-host/rust/src/placement.rs, packages/session-host/rust/src/lib.rs, packages/supervision/rust/src/portfolio.rs, src/cli/command-registry.mjs, bin/fgos.mjs, packages/component-authority/model/doors/execution-s-node-seam.yaml, .claude/agents/secretary.md, .claude/agents/supervisor.md, core/agents/, core/skills/fgos-secretary/, core/skills/fgos-supervisor/, packages/agent-start-context/goldens/, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/tests/permissions.rs | 7 | done |
| 1g | [Rotation native; the payload bridge of the run supervisor goes](phase-01g-rotation-native.md) | 1f | packages/session-host/rust/src/rotation/, packages/session-host/rust/tests/rotation.rs, packages/session-host/contracts/rotation-files.v1.json, apps/fgos/src/wiring/head_session/rotate.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/attempt_step.rs, packages/holder-lock/contracts/lock-registry.v1.json, src/session-rotation/, test/session-rotation/, test/session-host/head-rotation.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-1g.md, src/session-host/, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs, test/session-host/ | 8 | done |
| 1h | [Session layer close](phase-01h-session-layer-close.md) | 1g, 2 | plans/261124-1026-harden-next-round/reports/phase-01h-close.md | 9 | done |
| 3b | [Delete the dead dispatch facades](phase-03b-dead-dispatch-facades.md) | 3a | src/runner/dispatch/assignment-layout.mjs, src/runner/dispatch/confinement/, src/runner/dispatch/runner-config-error.mjs, domains/coding/harness/enrich-and-validate-contract.mjs, test/runner/dispatch-confinement-credential-hygiene.test.mjs, test/runner/dispatch-confinement-reaper-fence.test.mjs, test/runner/dispatch-r9-performance-cache.test.mjs, test/runner/provider-credential-renewal.test.mjs, test/golden-recorders/confinement-cleanup.recorder.mjs, test/golden-recorders/confinement-driver.recorder.mjs, packages/component-authority/model/doors/execution-s-node-seam.yaml, test/node-files-baseline.txt, test/suite-baseline.json | 9 | done |
| 3d | [Four Workflow doctor rows to Rust](phase-03d-workflow-doctor-rows.md) | 3c | apps/fgos/src/wiring/doctor/workflow.rs, apps/fgos/src/wiring/doctor/execution.rs, apps/fgos/src/wiring/doctor/mod.rs, packages/distribution/contracts/doctor-registry.v1.json, src/setup/registrations.mjs, src/setup/seat-binding-checks.mjs, src/setup/blind-steps-proven-pools.mjs, src/setup/workflow-catalog-reader.mjs, test/setup/, packages/component-authority/model/doors/choose-an-executor-from-a-capability-s-prefer-only-in-the-seat-binding-crate-ask-bind.yaml, packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml, test/node-files-baseline.txt, test/suite-baseline.json, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml, packages/component-authority/model/doors/execution-s-node-seam.yaml | 10 | done |
| 4b | [Delete four dead knowledge routes and nine sub-verbs](phase-04b-dead-report-routes.md) | 0 | src/report/knowledge-projection.mjs, src/report/authoritative-match.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, docs/doc-registry.md, docs/doc-registry.json, test/report/knowledge-lints.test.mjs, test/report/authoritative-match.test.mjs, test/cli/knowledge-deprecation.test.mjs, test/skills/knowledge-canary.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-4b.md, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs | 11 | done |
| 4c | [plan-lint native](phase-04c-plan-lint-native.md) | 0 | packages/execution/rust/src/plan_lint.rs, packages/execution/rust/src/lib.rs, packages/execution/rust/tests/plan_lint.rs, apps/fgos/src/wiring/plan_lint.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/plan_lint.rs, src/report/capability-plan-lint.mjs, test/report/capability-plan-lint.test.mjs, test/cli/plan-lint.test.mjs, src/cli/command-registry.mjs, bin/fgos.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-4c.md, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs, packages/component-authority/model/doors/execution-s-node-seam.yaml | 12 | done |
| 4d | [Delete dead setup, convention and identity files](phase-04d-dead-setup-files.md) | 0 | src/setup/checks.mjs, src/setup/mailbox-limits.mjs, src/setup/registrations.mjs, src/convention/seat-id.mjs, src/convention/convention-client.mjs, src/identity/directory-store.mjs, scripts/doc-health.mjs, scripts/convention-conformance.mjs, packages/event-store/contracts/consumers.v1.json, packages/component-authority/model/doors/global-fgos-path-cache.yaml, test/setup/, test/scripts/doc-health.test.mjs, test/convention/, test/identity/, test/node-files-baseline.txt, test/suite-baseline.json, packages/component-authority/model/doors/node-rows-bridge.yaml, packages/component-authority/model/doors/doctor-readiness-registry.yaml | 13 | done |
| 4e | [Repo tooling moves to scripts/lib](phase-04e-repo-tooling-to-scripts.md) | 1f, 4d | src/setup/instruction-projections.mjs, src/setup/outside-labels.mjs, src/setup/release-targets.mjs, src/setup/release-binary-path.mjs, src/setup/git-hooks.mjs, src/session-host/start-context.mjs, scripts/lib/, scripts/install-git-hooks.mjs, scripts/project-agents.mjs, scripts/write-test-marker.mjs, package.json, test/setup/, test/scripts/, test/rust-host/release-targets.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, src/setup/registrations.mjs | 14 | done |
| 4g | [Delete the frozen mailbox harnesses, the dispatch twins and the terminal-control facade](phase-04g-frozen-harnesses-and-twins.md) | 3b | scripts/lib/mailbox-behaviour-ack.mjs, scripts/lib/mailbox-behaviour-run.mjs, scripts/lib/mailbox-behaviour-score.mjs, scripts/lib/mailbox-behaviour-v7*.mjs, scripts/lib/mailbox-live-cli.mjs, scripts/lib/mailbox-live-confined.mjs, scripts/lib/mailbox-role-recorder.mjs, scripts/lib/mailbox-wake-probe.mjs, scripts/record-mailbox-hook-fixtures.mjs, test/scripts/mailbox-*, test/live/mailbox-behaviour*, test/fixtures/mailbox-behaviour/, src/runner/dispatch/, src/terminal-control/, test/runner/dispatch-*, test/runner/llm-accounts.test.mjs, test/runner/provider-*.test.mjs, test/runner/tier-cell.test.mjs, test/golden-recorders/credentials.recorder.mjs, test/golden-recorders/confinement-cleanup.recorder.mjs, test/helpers/ownership-marker.mjs, test/terminal-control/, test/setup/terminal-config.test.mjs, packages/component-authority/model/doors/agent-hook-table.yaml, packages/component-authority/model/doors/process-facts-proc.yaml, packages/component-authority/model/components.yaml, test/node-files-baseline.txt, test/suite-baseline.json, .fgos/config.yaml, packages/component-authority/model/doors/derive-executor-facts.yaml, packages/component-authority/model/doors/global-fgos-directory.yaml | 15 | done |
| 5c | [Porting store moves into the distill skill](phase-05c-porting-store-to-distill.md) | 0 | src/state/porting.mjs, src/state/porting-store.mjs, core/skills/distill/scripts/, package.json, docs/platform/distillery/spec.md, packages/event-store/contracts/consumers.v1.json, test/state/porting.test.mjs, test/state/porting-store.test.mjs, test/skills/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5c.md, core/skills/distill/, test/skills/distill-move.test.mjs, packages/component-authority/model/components.yaml, docs/platform/event-store/spec.md, docs/platform/architecture-map.md | 16 | done |
| 4a | [Verb manifest becomes checked-in data](phase-04a-verb-manifest-as-data.md) | 0 | src/cli/command-registry.mjs, src/cli/flag-check.mjs, scripts/export-command-selectors.mjs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-route-annotations.json, apps/fgos/src/routing.rs, apps/fgos/src/help.rs, .fgos/config.yaml, test/cli/command-registry.test.mjs, test/cli/fgos-manifest.test.mjs, test/rust-host/, docs/platform/host-invocation-routing/spec.md, packages/component-authority/model/doors/verb-manifest-projection.yaml, packages/component-authority/model/doors/render-cli-help-from-the-manifest.yaml, packages/component-authority/model/doors/decide-the-lane-of-an-invocation.yaml, packages/component-authority/model/doors/writer-and-session-id-environment.yaml, test/node-files-baseline.txt, test/suite-baseline.json, packages/component-authority/model/contracts.yaml, docs/platform/host-invocation-routing/contracts/command-route-descriptor.md, docs/platform/architecture-map.md | 17 | done |
| 4h | [T9 layer close](phase-04h-t9-layer-close.md) | 4a, 4g | plans/261124-1026-harden-next-round/reports/phase-04h-close.md | 18 | done |
| 3e | [Workflow ledger read side; status and records native](phase-03e-workflow-ledger-read-native.md) | 3d, 4a | packages/workflow/rust/src/ledger/, packages/workflow/rust/src/projection.rs, packages/workflow/rust/src/records.rs, packages/workflow/rust/src/digests.rs, packages/workflow/rust/src/admission/consent.rs, packages/workflow/rust/tests/projection.rs, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/questions.rs, src/setup/doctor-bridge.mjs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/rust/src/catalog.rs, bin/fgos.mjs, src/workflow/records.mjs, src/workflow/case-verbs.mjs, test/workflow/, test/node-files-baseline.txt, test/suite-baseline.json | 18 | done |
| 3f | [workflow propose native](phase-03f-workflow-propose-native.md) | 3e | packages/workflow/rust/src/propose/, packages/workflow/rust/tests/propose.rs, apps/fgos/src/wiring/workflow.rs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, src/workflow/propose.mjs, src/workflow/propose-classify.mjs, src/workflow/propose-frame.mjs, src/workflow/propose-validate.mjs, test/workflow/, packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml, test/node-files-baseline.txt, test/suite-baseline.json | 19 || done |
| 3g | [Workflow bindings rows: sentinel and pointer](phase-03g-workflow-bindings-rows.md) | 3f | apps/fgos/src/wiring/doctor/workflow.rs, packages/distribution/contracts/doctor-registry.v1.json, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, src/setup/workflow-case-checks.mjs, src/setup/registrations.mjs, test/setup/workflow-case-checks.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-3g.md | 20 || done |
| 3h | [Workflow ledger write side, close, prune and answer](phase-03h-workflow-ledger-write.md) | 3g | packages/workflow/rust/src/ledger/, packages/workflow/rust/src/lock.rs, packages/workflow/rust/src/runtime.rs, packages/workflow/rust/src/bindings.rs, packages/workflow/rust/src/close.rs, packages/workflow/rust/tests/ledger_write.rs, apps/fgos/src/wiring/workflow.rs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/workflow/ | 21 || done |
| 3i | [Native admission; the admission peer goes](phase-03i-workflow-native-admission.md) | 3h | packages/workflow/rust/src/admission/, packages/workflow/rust/src/inherit.rs, packages/workflow/rust/src/gate.rs, packages/workflow/rust/tests/admission.rs, apps/fgos/src/wiring/run.rs, apps/fgos/src/wiring/execution_routes.rs, packages/execution/engine/src/unit_run/peer.rs, packages/execution/engine/src/unit_run/mod.rs, packages/execution/engine/tests/unit_run.rs, packages/execution/contracts/admission-peer/, src/native/execution-door.mjs, src/runner/work-dispatch.mjs, src/runner/fanout-batch.mjs, src/runner/operation-choice.mjs, packages/component-authority/model/doors/case-admission-crosses-the-process-boundary-only-through-the-peer-protocol.yaml, test/workflow/ | 22 || done |
| 3j | [Workflow start and resume native; src/workflow deleted but the kernel trio](phase-03j-workflow-start-resume-native.md) | 3i | packages/workflow/rust/src/start.rs, packages/workflow/rust/src/proposer.rs, packages/workflow/rust/src/handoff.rs, apps/fgos/src/wiring/workflow.rs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, src/workflow/, src/verbs/state/read.mjs, test/workflow/, test/cli/fgos-workflow.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-3j.md, packages/host-runtime/contracts/command-manifest.json | 23 || done |
| 3k | [Execution seam shrink and T6 layer close](phase-03k-execution-seam-shrink-t6-close.md) | 3j, 3b | src/native/execution-door.mjs, packages/execution/node-addon/src/execution.rs, packages/component-authority/model/doors/list-run-directories.yaml, packages/component-authority/model/doors/execution-s-node-seam.yaml, test/architecture.test.mjs, test/native/execution-door.test.mjs, docs/platform/workflow/spec.md, test/node-files-baseline.txt, plans/261124-1026-harden-next-round/reports/phase-03k-close.md | 24 || done |
| 5d | [Runner engine and take, pick, return, unclaim deleted](phase-05d-runner-engine-and-take-pick.md) | 3k, 4h, 5a, 5b | src/runner/, bin/fgos-runner.mjs, src/state/runtime-coordination.mjs, core/skills/fgos-fanout/, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-routes.json, bin/fgos.mjs, package.json, test/runner/, test/cli/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5d.md, core/task-specs/fgos-fanout.md, packages/host-runtime/contracts/command-manifest.json, plugins/fgOS/skills/deliver/, plugins/fgOS/skills/pick/, plugins/fgOS/skills/return/, plugins/fgOS/skills/terminal/, plugins/fgOS/skills/terminal-close/ | 25 | parked |
| 5e | [review, reject, catchup and promote-to-component deleted](phase-05e-review-reject-catchup-deleted.md) | 5d | src/verbs/merge/review.mjs, src/verbs/merge/reject.mjs, src/verbs/merge/catchup.mjs, src/verbs/merge/promote-to-component.mjs, src/state/cleanup-harness.mjs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/cli/, test/verbs/, test/node-files-baseline.txt, test/suite-baseline.json, packages/host-runtime/contracts/command-manifest.json, test/architecture.test.mjs, changelog.d/261214-2000-harden-5e.md | 26 | parked |
| 5f | [approve, sync-root, merge and Work Land deleted; consent and Iron Law on land](phase-05f-approve-merge-onto-land.md) | 5e | src/verbs/merge/, src/runner/iron-law-gate.mjs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, src/setup/registrations.mjs, packages/distribution/contracts/doctor-registry.v1.json, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/cli/, test/verbs/, docs/platform/runner/spec.md, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5f.md, apps/fgos-gateway/, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, src/native/human-gate-door.mjs, packages/host-runtime/contracts/command-manifest.json, plugins/fgOS/skills/approve/, plugins/fgOS/skills/merge-list/, plugins/fgOS/skills/merge-loop/, plugins/fgOS/skills/merge-next/ | 27 | parked |
| 5g | [Intake verbs deleted: add, submit, discover, plan](phase-05g-intake-verbs-deleted.md) | 5f | src/intake/, src/verbs/state/step.mjs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/intake/, test/cli/, test/direct/, test/parity/, test/state/, test/rust-host/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5g.md, packages/host-runtime/contracts/command-manifest.json, plugins/fgOS/skills/submit/, plugins/fgOS/skills/discover/, plugins/fgOS/skills/discover-loop/, plugins/fgOS/skills/discover-next/, plugins/fgOS/skills/plan/, plugins/fgOS/skills/plan-loop/, plugins/fgOS/skills/plan-next/, plugins/fgOS/skills/coding-shape-distill/ | 28 | parked |
| 5h | [Work lifecycle verbs deleted](phase-05h-work-lifecycle-verbs-deleted.md) | 5g | src/verbs/state/edit.mjs, src/verbs/state/move.mjs, src/state/, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/direct/, test/cli/, test/state/, test/rust-host/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5h.md, packages/host-runtime/contracts/command-manifest.json, plugins/fgOS/skills/ask/, plugins/fgOS/skills/answer/, plugins/fgOS/skills/move/, plugins/fgOS/skills/cleanup-loop/, plugins/fgOS/skills/cleanup-next/, plugins/fgOS/skills/retro-loop/, plugins/fgOS/skills/retro-next/ | 29 | parked |
| 5i | [Work read verbs, views and Work doctor rows deleted; worker-slot row native](phase-05i-work-read-verbs-and-doctor-rows.md) | 5h | src/verbs/state/read.mjs, src/state/, src/setup/registrations.mjs, packages/distribution/contracts/doctor-registry.v1.json, apps/fgos/src/wiring/doctor/supervision.rs, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, scripts/verify-fanout-overlap.mjs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml, test/direct/, test/cli/, test/state/, test/setup/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5i.md, packages/host-runtime/contracts/command-manifest.json, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, plugins/fgOS/skills/list/, plugins/fgOS/skills/show/, plugins/fgOS/skills/ready/, plugins/fgOS/skills/graph/, plugins/fgOS/skills/stale/, plugins/fgOS/skills/triage/, plugins/fgOS/skills/rollup/, plugins/fgOS/skills/conflicts/, plugins/fgOS/skills/goal/ | 30 | parked |
| 5k | [Knowledge verbs native; report verbs settled](phase-05k-knowledge-verbs-native.md) | 5i, 5j | apps/fgos/src/wiring/knowledge.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, packages/documentation/rust/src/knowledge/, src/state/knowledge-registry.mjs, src/report/, scripts/knowledge-bootstrap.mjs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/report/, test/state/, test/cli/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5k.md, packages/host-runtime/contracts/command-manifest.json | 31 | parked |
| 5l | [decision-question hook native](phase-05l-decision-question-hook-native.md) | 5k | packages/questions/rust/src/free_text.rs, packages/questions/rust/src/lib.rs, packages/questions/rust/tests/free_text.rs, apps/fgos/src/wiring/decision_question_hook.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, src/state/decision-question.mjs, src/runner/hook.mjs, scripts/decision-question-hook.mjs, test/scripts/decision-question-hook.test.mjs, test/cli/hook-native-kinds.test.mjs, packages/host-runtime/contracts/command-routes.json, bin/fgos.mjs, test/node-files-baseline.txt, test/suite-baseline.json, packages/host-runtime/contracts/command-manifest.json | 32 | parked |
| 5m | [Work store core and rebuild deleted](phase-05m-work-store-core-deleted.md) | 5l | src/state/, src/verbs/events/, src/setup/doctor-bridge.mjs, scripts/, test/cli/helpers/fgos-cli-harness.mjs, test/state/, test/event-store/, packages/event-store/contracts/consumers.v1.json, packages/holder-lock/contracts/lock-registry.v1.json, packages/component-authority/model/doors/read-and-clear-a-hot-mutex-record.yaml, packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml, packages/component-authority/model/components.yaml, packages/work-state/rust/src/work_source.rs, apps/fgos/src/wiring/metrics_sources.rs, bin/fgos.mjs, packages/host-runtime/contracts/command-routes.json, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5m.md, packages/host-runtime/contracts/command-manifest.json | 33 | parked |
| 5n | [Shared runner adapters, domain registry and seat client deleted](phase-05n-shared-adapters-deleted.md) | 5m | src/runner/, src/state/domain-registry.mjs, src/state/domain-compile.mjs, scripts/build-domain-registry.mjs, src/seat-binding/, src/workflow/, packages/distribution/contracts/doctor-registry.v1.json, src/setup/registrations.mjs, packages/component-authority/model/doors/admit-store-access.yaml, packages/component-authority/model/doors/agent-definition-tier-directories.yaml, packages/component-authority/model/doors/capability-rows-hold-jobs-and-tool-abilities.yaml, packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml, test/runner/, test/state/, test/scripts/, test/workflow/, test/node-files-baseline.txt, test/suite-baseline.json, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, test/rust-host/closing-block.test.mjs, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, changelog.d/261214-2000-harden-5n.md | 34 | parked |
| 5o | [Low-layer Node facades deleted; scripts read through the host](phase-05o-low-facades-deleted.md) | 5n | src/holder-lock/, src/event-store/, src/config/, src/observe/, src/util/, src/cli/, src/native/, scripts/, scripts/lib/yaml.mjs, .githooks/pre-commit, package.json, test/, packages/component-authority/model/doors/, test/node-files-baseline.txt, test/suite-baseline.json, src/runner/main-checkout-activity.mjs, bin/fgos.mjs | 35 | parked |
| 5p | [bin/fgos.mjs, the doctor bridge and the rest of src deleted](phase-05p-bin-and-bridge-deleted.md) | 5o | bin/fgos.mjs, src/, apps/fgos/src/wiring/doctor/bridge.rs, apps/fgos/src/wiring/doctor/mod.rs, apps/fgos/src/wiring/dispatch_decide.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/init.rs, src/setup/bin-discovery.mjs, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/doors/node-rows-bridge.yaml, packages/component-authority/model/doors/doctor-readiness-registry.yaml, packages/component-authority/model/components.yaml, test/, test/node-files-baseline.txt, test/suite-baseline.json, changelog.d/261214-2000-harden-5p.md, scripts/build-skill-wrappers.mjs | 36 | parked |
| 5q | [Release ships without Node](phase-05q-release-without-node.md) | 5p | packages/distribution/, packages/host-runtime/, packages/execution/node-addon/, apps/fgos/src/legacy_exec.rs, apps/fgos/src/main.rs, apps/fgctl/, Cargo.toml, Cargo.lock, package.json, scripts/build-rust-distribution.mjs, scripts/lib/, docs/platform/packaging-distribution/, docs/platform/host-invocation-routing/contracts/legacy-payload.md, packages/component-authority/model/doors/no-node-from-native-packaging.yaml, packages/component-authority/model/doors/decide-the-lane-of-an-invocation.yaml, packages/component-authority/model/doors/kernel-lock-primitive.yaml, test/, changelog.d/261214-2000-harden-5q.md, .github/workflows/release-assets.yml, packages/run-supervisor/, apps/fgos/ | 37 | parked |
| 5r | [Program close and integration](phase-05r-program-close.md) | 5q, 1h, 4h | plans/261124-1026-harden-next-round/reports/program-close.md, plans/261124-1026-harden-next-round/reports/phase-00-recount.md | 38 | parked |

Every `draft` phase can run now; the `parked` ones wait on the gate door plan and, after that,
run in table order. Phases that share a wave touch disjoint files: 2 with 1a, 3a and 5b with 1b, 3c and 5j
with 1c, 4f with 1d, 3b with 1h, 3e with 4h. A tree with only some phases landed is green: each phase moves every caller of what
it deletes in the same change (L10) and leaves no twin, and a parked phase starts from whatever the gate plan landed.

### Phase rules (every phase)

- Read the phase file, its inputs and the area spec before code (`before-touching-code`). Prior art for each port is
  the Node file being replaced and the Rust twin the inventory names; reuse the twin, never write a second one.
- Before deleting a file, `rg` its path and exports across `src bin scripts test core domains apps packages`; move
  every caller in the same change (L10) or leave the file to the phase that owns its last caller.
- A retired Node test names in the commit the Rust test that now owns its behaviour, or says the behaviour was
  removed (one proof). New Rust tests go in the crate that owns the module.
- Remove each deleted file's line from `test/node-files-baseline.txt` in the same commit; refresh
  `test/suite-baseline.json` with `node scripts/test-proof-inventory.mjs --write-baseline` when the suite check asks.
  Run `node scripts/git-one-door-scan.mjs --root . --write-census` when a scan test asks; the land regenerates it too.
- A user-visible change adds one `changelog.d/` fragment.
- No plan ids or phase numbers in code or code comments. Conventional commits ending with the Co-Authored-By line the
  owner's session gives; commit on `plan/harden-next-round` (or a phase worktree branch merged into it); never push.
- A phase that cannot meet a step inside its footprint stops, records the reason in its own report under `reports/`,
  and leaves the rest to the phase that owns the file.

Sizes (agent sessions, from the phase files): T2–T3 7, T8 0.25, T6 12.5, T9 6.25, T7 21.5 with the close. About 48 sessions in 38 waves; the draft phases are about 17 of them. A phase sized above one session runs as checkpointed sessions on one branch (its file says so).

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| decision ids for the layer decision records (1a, 3a, 5a, 4a, 5q) | fgos identity mint d-adr --json | the phase's agent |
| one-door placement of new modules before code | fgos authority check --all | the phase's agent |
| footprint overlap of the phase table after each edit | fgos resource-check --plan plans/261124-1026-harden-next-round | the phase's agent |
| closing gate on the combined branch | fgos release check --worktree /home/vantt/projects/forgent-worktrees/261124-1026-harden-next-round | fg-server2 |
| land gates and regenerate edited by 4a and 4g reach main first (the land reads main's config) | fgos land --paths .fgos/config.yaml | fg-server2 |
| land, stage, activate, doctor and smoke, only at a landable checkpoint (below) | fgos land plan/harden-next-round | fg-server2 |

Owner instruction 2026-12-14: on this branch, no backlog claim or set, no supervisor raise, no push or land by the
agents; a step the standing rule gives to the supervisor as a chore is done by the phase's agent on the branch.

### Cleanup

Standing rule, done by fg-server2 at land. Phase worktrees made for parallel waves are removed by the agent that made
them with `fgos worktree remove --delivered-to plan/harden-next-round` once merged into the branch.

### Beyond the rule

| item | question |
|---|---|
| Merge consent moves when `fgos approve` is deleted (trust boundary; owner decision 55) | Q-D, answered (a) 2026-12-14: `fgos land` calls the human gate's `require` (question store `q-wvjqtaxbze`); 5f still waits on the gate door plan |
| Release manifest V1 is a frozen contract; dropping Node changes it | Q-E, answered (a) 2026-12-14: schema version 2, release notes tell users to upgrade fgctl first (question store `q-robkowdwg2`); 5q still waits on the gate door plan chain |
| Porting state and L3 (truth in JSONL) | Q-C: (b) failed (no host append door, `reports/phase-05c-blocked.md`); decided D (owner, 2026-12-15, chat): porting state goes back to the distill skill, its own append-only JSONL is the truth |

No new component or locked-law change: the workflow crate is a path of an existing row, and the native hooks run with
the grants of the Node hooks they replace. HARDEN decision 76(b) ("no native Rust hook") is superseded by agent
decision D-R4, because the owner-approved zero-Node outcome leaves no Node to keep the hook in; this closes program Q1
of hand-off row `p-kmjpeyui2e` (phase 1a records it) and is reported to the owner, not asked. Q-C, Q-D and Q-E carry
answers since 2026-12-14; no owner question holds a phase any more.

### Split

Smallest parallel pieces, cut by file boundary inside each layer; a Rust-only or text-only phase rides a wave beside
the serial deleter of that wave. Deletion is one big step per phase with its reverse path (the phase's revert), never
a staged twin; Workflow's ledger writers (3h–3j) are three phases on one branch that land together.

## Owner questions

Not asked through `fgos questions` (owner instruction 2026-12-14: no ceremony); they are in the hand-off to the
owner and in `reports/phase-00-recount.md` §7. Answers recorded 2026-12-14: Q-D and Q-E answered by the owner (store
ids below); Q-A, Q-B, Q-C and Q-F take their defaults, the owner did not object (2026-12-14 21:46).

- Q-A: open items of other projects in the old Work store: changelog note (default) or a `fgos migrate` importer.
  Phases 5g–5m. **Default (a) taken: changelog note.**
- Q-B: coding-domain skills that drive the old Work lifecycle: rewrite onto native doors (default) or retire. Phase 5a.
  **Default (a) taken: rewrite onto native doors.**
- Q-C: where porting state lives once `src/state` goes (L3): event stream through the host (recommended), the distill
  skill's own markdown, or a native porting verb. Phase 5c. **Decided D (owner, 2026-12-15): the distill skill owns the porting record (its own JSONL); the platform carries none.**
- Q-D: where human merge consent lives once `fgos approve` is deleted: `fgos land` calls `require` (recommended), a
  thin native `approve`, or consent ends with `approve`. Phase 5f. **Answered (a): `fgos land` calls the human gate's
  `require` (`q-wvjqtaxbze`).**
- Q-E: the release manifest without Node: schema version 2 with an exactly-one-payload rule (recommended) or V1 kept
  with an added optional field. Phase 5q. **Answered (a): schema version 2; release notes tell users to upgrade fgctl
  first (`q-robkowdwg2`).**
- Q-F: approve the carry-over items phase 0 declines (`reports/phase-00-recount.md` §5: H9c, first-run text, H11, the
  H3 MUST fails) or name the ones to reopen. Program close (5r). **Default (a) taken: the declines stand.**

## Risks and rollback

| Risk | Effect | Proof point / mitigation |
|---|---|---|
| The gate door plan stalls | The parked phases wait; T6 and T7 do not finish | The draft phases deliver T2–T3, T8, the T6 kernel and most of T9 regardless; the close report of 4h names the remainder |
| The gate plan lands a shape the parked phases did not assume | Rework in 3e–3i, 5f | Each parked phase re-reads the gate plan's landed files as its first step and records what changed |
| A rotation in flight while the native rotation lands (1g) | A head loses its hand-off | Lineage files stay byte-compatible both ways; fg-server2 lands 1f–1g in a quiet window |
| Pre-commit calls a beacon op the activated host lacks | Commits in main refused (fail-closed) | 1c ships the Rust op only; the hook switches in 5o, releases later, when the op is on the activated host |
| An older activated release is rolled back to after 5q | fgctl reads a manifest without `legacyNode` | 5q keeps the old fields optional for one release and bumps the schema version |
| Another project relies on a deleted Work verb | Its scripts fail | Q-A; the changelog names each deleted verb and its native door |
| Shared-file conflicts with branches landing meanwhile | Rebase work | `fgos land` rebases; the per-line edits of `test/node-files-baseline.txt` and the route table conflict only on the same line |

Rollback: revert phase commits in reverse order from the branch tip (a middle phase does not revert alone: later
phases edit the same baseline and registry lines). Reverting restores the Node path; no phase changes the format of
state outside the tree (beacon v1, lineage files, case ledgers, tickets, Work events and caches stay as they are),
except 5q's manifest (Q-E answered (a): schema version 2). After a land, `fgctl repair` reactivates the previous
release.

**Landable checkpoints.** fg-server2 lands the branch only at the end of one of these, never between: after 1g and 2
(session and supervision done); after 4g (wave 15, every runnable phase); after 3k (Workflow done: 3h–3j land as one
drop, so the case ledger never has two writers on main); after 5i; after 5q (5p deletes `bin/fgos.mjs`, which the
builder needs until 5q). The agent that finishes a checkpoint records its commit SHA in `reports/checkpoints.md`.
