# T9 inventory: host, surface, packaging, report, and the low-layer Node facades

Input to phase 0 (2026-12-14), written by a read-only inventory agent on `74d843425c`. `run-one <file>` is the one-file test door defined in `phase-00-recount.md`. The decisions that settle its open questions are in `phase-00-recount.md` §6; where they differ, §6 wins.

Tree: worktree `261124-1026-harden-next-round` at `74d843425c` (read only). Data: `the importer graph (phase-00-recount.md, method)`,
`doors.json`, spot-checked with `rg`/`grep`. Line numbers cite that tree.

## 0. Findings that change the frame

1. **Phase order limits what T9 can delete.** The order is T2–T3 → T8 → T6 → **T9** → T7
   (`plans/261124-1026-harden-next-round/plan.md:137`). Almost every Node file in T9's scope is a facade whose last
   importers are Work/runner/session/workflow files (`src/state/**`, `src/runner/**`, `src/workflow/**`,
   `src/session-host/**`). So most of the facades **die in T7's final slice, not in T9**. T9 can only delete the dead
   files and the routes it owns, make the verb manifest data, and move repo tooling off `src/`.
2. **The knowledge/report verbs are Work-store verbs.** `knowledge`, `topic`, `doc` (non-native subs), `decision`,
   `report`, `rollup`, `context-render`, `decision-index`, `docs-index` and `doc-sources` all read or write the Work view
   through `src/state/store.mjs` (`listWork`, `addDecision`, `*TopicStore`, `*DocStore`, `attestDocStore`,
   `handoffCaptureStore`: `src/state/store.mjs:1978-2034`). The only Rust Work reader is read-only
   (`packages/work-state/rust/src/work_source.rs`). It has no writer and no fold of topics, docs or decisions.
   - Porting the writers in T9 would create a second writer door for the Work store before T7 builds the one door
     (design principles 1 and 7, L10). The decision 78 council may also reshape Work.
   - Verdict: T9 **deletes** the dead routes and sub-verbs (§2) and **ports `plan-lint`** (no Work dependency). The
     live Work-view verbs go to T7 (question Q1).
3. **`no-node-from-native-packaging` and `node-rows-bridge` cannot close in T9**, although phase 4's Verify and D22 say
   they do.
   - `no-node-from-native-packaging` closes when `requires.node` leaves the manifest. That needs a Node-free payload,
     which only comes after T7.
   - `doctor-bridge.mjs` also serves the Work phases `work-store-init`, `work-dispatch-hint` and `work-questions`
     (`src/setup/doctor-bridge.mjs:9-60`), and 13 bridged rows of T6 and T7.
   - Recommendation: reassign both rows to T7 (with `retiredBy` rewritten to name T7). Phase 4's grep proof still holds.
4. **The `legacy-node` payload root is not only Node.**
   - 13 Rust files (97 references) use `components.legacyNode.root` as the root of the shipped content: core, domains,
     agents, contracts (for example `apps/fgos/src/wiring/agents.rs:5`, `doc_locate.rs`, `start_context.rs`,
     `backlog_host.rs`).
   - `rc_lines.rs:36` and `launcher.rs:166` source `scripts/fgos-shell-integration.sh` from it.
   - So the T7 packaging slice **renames** it (to a content payload with no `entry`); it does not delete it.
   - The native addon also dies with Node: `packages/execution/node-addon` holds 6,462 Rust lines, and the manifest has
     `components.nativeAddon` (`manifest.rs:80-136`).
5. **Verb manifest end shape** (§6): Rust already embeds both generated files (`apps/fgos/src/routing.rs:22`,
   `apps/fgos/src/help.rs:17`). The Node registry is only the authoring source. Make the two JSON files the source in
   T9's first slice, owned by `host-runtime`. `components.yaml` host-runtime `owns` already lists "host command routing
   and its route, manifest and annotation contracts".

## 1. File table

Legend for **live?**:
- `bin` means bin/fgos.mjs.
- `bridge` means src/setup/doctor-bridge.mjs.
- `L:x` means the last live importers sit in layer x.

Legend for **verdict**:
- `del-T9` means delete in a T9 slice.
- `del-T7` means delete with its last importer in T7's final slices.
- `move-to-script` means it is repo tooling.

Test counts come from graph.json.

### src/cli (3,632 lines)

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| src/cli/command-registry.mjs | 3504 | verb manifest authoring source (help + route declarations) | bin; `src/verbs/merge/iron-law-level.mjs` (comment only, :27); `scripts/export-command-selectors.mjs` | `packages/host-runtime/contracts/command-{manifest,routes}.json` read by `apps/fgos/src/help.rs`, `routing.rs` | T9-1: shrink to a ~60-line JSON loader; del-T7 | 12 (`test/cli/command-registry.test.mjs`, `test/rust-host/command-routes.test.mjs`, `test/cli/fgos-manifest.test.mjs`, `test/rust-host/generate-vectors.mjs`) |
| src/cli/exit-codes.mjs | 13 | category → exit map | bin, bin/fgos-runner, runner/loop, util/store-error | `packages/host-runtime/rust/src/exit_codes.rs` (same `exit-codes.v1.json`) | del-T7 | 8 (`test/cli/exit-code-table.test.mjs`) |
| src/cli/flag-check.mjs | 54 | unknown-flag refusal | bin; export script | `routing.rs` (accepted_flags/subcommand_flags) | del-T7 (T9-1 makes it read JSON) | 3 (`test/cli/unknown-flag-rejection.test.mjs`) |
| src/cli/parse-args.mjs | 37 | argv parser twin | bin; `scripts/write-test-marker.mjs` | `packages/host-runtime/rust/src/cli_args.rs` | del-T7; T9-5 repoints the script | 5 (`test/cli/parse-args-vectors.test.mjs`, shared vectors) |
| src/cli/verb-exit.mjs | 24 | exit code from a verb result | bin | host outcome table (`apps/fgos/src/cli_presenter.rs`) | del-T7 | 2 (`test/cli/verb-exit.test.mjs`) |

### src/setup (3,336 lines; the T6 bodies are excluded below)

**Excluded as T6 Workflow doctor bodies:**
- `workflow-case-checks.mjs` 46
- `seat-binding-checks.mjs` 190
- `blind-steps-proven-pools.mjs` 150
- `workflow-catalog-reader.mjs` 53: their shared reader, also used by the T6 row `workflow-capabilities-configured`.

**Work doctor bodies inside `registrations.mjs`** (T7, phase-05 handoff):
- `domain-registry-compiled` (:671-678)
- `work-classification-vocabulary` (:778-806)
- `work-step-vocabulary` (:825-851)
- `work-recorded-conflicts` (:858-873)
- `root-drift` (:716, :879)
- `delivered-not-on-trunk` (:900-945)
- `worker-slots-ceiling-usable` (:1016-1028, runner)

**T6 rows inside `registrations.mjs`:**
- `runner-patterns-config` (:283-658, bridge:S6b)
- `workflow-capabilities-configured` (:959-1008)

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| src/setup/registrations.mjs | 1080 | doctor body map + bridged row bodies + `IRON_LAW_LEVELS` | bridge; `verbs/merge/iron-law-level.mjs` (L:T7); bin; agent-roster/knowledge-registry (comment) | `packages/distribution/rust/src/doctor.rs` + `apps/fgos/src/wiring/doctor/**` | del-T7 (after T6 and T7 port their rows). Dead exports today: `checkAgentClaimsResolve`, `allAgentYamlFiles`, `readAgentSkills` (test-only) | 8 |
| src/setup/doctor-bridge.mjs | 189 | payload script the host starts for bridged rows and Work phases | Rust `apps/fgos/src/wiring/doctor/bridge.rs:34`; also `dispatch_decide.rs`, `questions.rs:544`, `init.rs:20` | none: it *is* the bridge | del-T7 with `bridge.rs` (1,031 lines) | 3 (`test/setup/doctor-bridge.test.mjs`, `test/portfolio/work-questions.test.mjs`) |
| src/setup/checks.mjs | 23 | re-export shim | tests only (prod 0) | n/a | del-T9 (T9-4); repoint 7 tests to registrations.mjs | 7 |
| src/setup/bin-discovery.mjs | 128 | 3-tier fgos bin resolution, PATH walker, bin-cache reader | `scripts/herdr-cockpit-notify.mjs`; `src/evolve/iron-law.mjs:41` (a path string in a rule) | `packages/distribution/rust/src/bin_cache.rs`; `fgos_process::spawn::resolve_program` | del-T9 (T9-4) | 2 (`test/setup/bin-discovery.test.mjs`, `test/evolve/iron-law.test.mjs`) |
| src/setup/git-hooks.mjs | 39 | wire `core.hooksPath`; `mainCheckoutHookWired` | `scripts/install-git-hooks.mjs`, `scripts/git-one-door-scan.mjs`, registrations re-export | doctor row `main-checkout-hook-wired` is `rust:git`; `packages/git/rust/src/lib.rs:528 ensure_hooks` | move-to-script (T9-5); the doctor half is a twin, so delete it | 1 |
| src/setup/instruction-projections.mjs | 533 | render core/instructions into the managed AGENTS.md block + ledger | skill-wrappers only, so `npm run build:skills` | none (Rust only reads outside text: `outside_text.rs`) | move-to-script (T9-5). It imports `session-host/start-context.mjs` (L:T2–T3) and the native door | 1 |
| src/setup/skill-wrappers.mjs | 606 | assemble skills, .claude wrappers, plugin mirror | `scripts/build-skill-wrappers.mjs`; registrations (`ownedSkillNames`, dead row) | none | move-to-script (T9-5) | 2 (`test/setup/skill-wrappers.test.mjs`, `test/skills/fgos-mirror.test.mjs`) |
| src/setup/outside-labels.mjs | 192 | label held outside units after a capture | instruction-projections only | `packages/distribution/rust/src/outside_text.rs` (scan); labels call `fgos dispatch decide` / `fgos run` | move-to-script with instruction-projections (T9-5) | 1 |
| src/setup/mailbox-limits.mjs | 49 | mailbox config reader for setup | nobody (prod 0) | `packages/distribution/rust/src/agent_hooks.rs`, `apps/fgos/src/wiring/mailbox_config.rs` | del-T9 (T9-4) | 1 (`test/setup/agent-hooks.test.mjs`) |
| src/setup/release-binary-path.mjs | 16 | `.exe` suffix for a cargo binary | `scripts/build-rust-distribution.mjs` (prod 0) | n/a (tooling) | move-to-script (T9-5) | 5 (`test/rust-host/release-tree.test.mjs`, `fgctl-init*.test.mjs`) |
| src/setup/release-targets.mjs | 57 | release platform table | 4 scripts (build, ci-asset-server, release-artifact, package-release-assets) (prod 0) | `packages/distribution/rust/src/targets.rs` (host_target) | move-to-script (T9-5) | 3 (`test/rust-host/release-targets.test.mjs`, `test/scripts/release-packaging.test.mjs`) |

### src/report (2,056 lines). The whole component is `learning-docs-registry`.

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| src/report/capability-plan-lint.mjs | 823 | `plan-lint`: plan/phase unit and capability lint | bin `plan-lint` (callers: `core/skills/fgos-run/SKILL.md:46-48`, `fgos-cook/references/reading-ak-plans.md:5`) | partly: `fgos_execution::unit::validate_unit` (via `node-addon/src/execution.rs:396`), shipped catalog, vocabulary | port → `packages/execution/rust` (lint use case) + `apps/fgos/src/wiring` (T9-3) | 3 (`test/report/capability-plan-lint.test.mjs`, `test/cli/plan-lint.test.mjs`) |
| src/report/decision-index.mjs | 351 | project scoped decisions → `docs/decisions/index.md` | bin `decision-index` (AGENTS.md names the door) | none (reads Work decisions) | T7 (Work-view reader, Q1) | 4 |
| src/report/enduser-index-generate.mjs | 158 | `docs-index` → `docs/enduser-docs-index.json` | bin `docs-index` (`core/skills/fgos-indexing/SKILL.md:29`) | none (reads `listWork`) | T7 (Q1) | 3 |
| src/report/enduser-index.mjs | 141 | end-user index builder; `findSourceCaptureIds` | enduser-index-generate; bin `doc-sources` | none | T7 (the doc-sources half dies in T9-2) | 2 |
| src/report/context-render.mjs | 53 | render the Locked-decisions table into CONTEXT.md | bin `context-render` (coding-exploring skill); `intake/plan.mjs` | none | T7 (Work) | 2 |
| src/report/knowledge-lints.mjs | 226 | `knowledge status` findings | bin | none | T7 (with `knowledge`) | 2 |
| src/report/knowledge-projection.mjs | 49 | `doc-registry` md/json projection | bin `doc-registry` only | none | del-T9 (T9-2) | 2 |
| src/report/knowledge-resolver.mjs | 131 | resolve doc path in the knowledge view | bin, enduser-index, knowledge-lints, state/cleanup-harness, state/knowledge-registry | none | T7 | 4 |
| src/report/authoritative-match.mjs | 101 | `authoritative-match` + duplicate claims | bin (route, 0 callers); knowledge-lints | none | T9-2: delete the route; keep `findDuplicateAuthoritativeClaims` for knowledge-lints until T7 | 2 |
| src/report/item-trace.mjs | 33 | outcome entry shape | bin `doc-sources`; `verbs/merge/review.mjs` (L:T7) | none | del-T7 | 1 |

### src/native (1,708 lines): the Node → Rust addon/host door. Everything here dies with the payload.

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| src/native/door.mjs | 128 | locate/verify/load the combined addon; canonicalJson, replaceDurably, YAML | 27 prod (runner, session-host, workflow, state); scripts `git-addon-stage`, `test-deps`, `run-tests` | `packages/execution/node-addon` over each crate | del-T7 (with the node-addon crate) | 19 |
| src/native/execution-door.mjs | 749 | Execution's Node seam | 50 prod (workflow, runner, session-host); `scripts/lib/mailbox-live-confined.mjs` | `packages/execution/rust` | del-T7 | 35 |
| src/native/host-bin-path.mjs | 220 | which host binary an activation runs | 14 prod; `.githooks/pre-commit:29`; scripts `v-spawn-bench`, `test-proof-inventory` | `packages/distribution/rust/src/shim.rs` / launcher | del-T7; pre-commit repointed in F1 | 13 |
| src/native/host-bin.mjs | 126 | resolve + invoke the host | 9 prod; scripts `doc-health`, `plan-contract-check`, `mailbox-live-confined` | same | del-T7; scripts repointed (T9-5 / F1) | 10 |
| src/native/process-identity.mjs | 30 | process facts client | 10 prod; 6 scripts (`run-tests`, `test-deps`, `test-file-watchdog`, `run-rust-dev-host`, …) | `packages/process/rust` | del-T7; scripts → F1 | 11 |
| src/native/stop-processes-inside.mjs | 83 | kill processes under a dir | runner/dispatch/confinement/cleanup; scripts `run-tests`, `run-rust-dev-host`, `test-file-watchdog` | `packages/process/rust` (containment) | del-T7; scripts → F1 | 3 |
| src/native/spawn-detached-fgos.mjs | 91 | detached `node bin/fgos.mjs` child | event-store/maintenance, session-host, workflow/case-start | `apps/fgos/src/invocation_doors.rs` | del-T7 | 2 |
| src/native/proof-helpers.mjs | 182 | digests, canonical JSON, fsynced publish | runner/dispatch, workflow | `packages/durable-file`, `packages/canonical-json` | del-T7 | 5 |
| src/native/payload-root.mjs | 53 | legacy-node payload root from manifest | event-store/consumers, door, seat-binding, workflow/loader | `apps/fgos/src/legacy_exec.rs::resolve_payload` | del-T7 | 2 |
| src/native/legacy-view.mjs | 26 | legacy RunResult status view | execution-door | `packages/run-result` | del-T7 | 0 |
| src/native/dispatch-depth.mjs | 12 | `FGOS_DISPATCH_DEPTH` | bin | host | del-T7 | 1 |
| src/native/dispatch-error.mjs | 20 | DispatchError class | bin, execution-door | host | del-T7 | 0 |

### src/holder-lock (1,771 lines): facade over `packages/holder-lock/rust`

| path | lines | job | live? | verdict | tests |
|---|---|---|---|---|---|
| index.mjs | 671 | lock port facade | 15 prod (runner, workflow, session-rotation); `.githooks/pre-commit:30`; scripts `git/e1-power-cut`, `git/e3-bench`, `lib/full-suite-queue` | del-T7 (F1); pre-commit and full-suite-queue repointed to the host lock route | 49 |
| driver.mjs | 249 | in-process addon driver; the one `holderLock.take(` | index, hold-transport, state-root; `.githooks/pre-commit:31` | del-T7 | 2 |
| hold-transport.mjs | 500 | Windows `fgos internal lock-hold` helper | index | del-T7 | 2 |
| hot-guard.mjs | 81 | critical-section depth guard | seat-binding/client, state/hot-lock, runtime-coordination | del-T7 | 3 |
| lock-scope.mjs | 72 | rank-ordered scope | index | del-T7 | 1 |
| protocol.mjs | 50 | route wire facts | holder-lock/*, execution-door | del-T7 | 0 |
| registry.mjs | 85 | lock registry reader (shared JSON) | index | del-T7 | 0 |
| state-root.mjs | 50 | process state root | event-store/native, index, confinement/attestation-store | del-T7 | 2 |
| format-lock-duration.mjs | 13 | "2m15s" | bin, session-host/head-request | del-T7 | 2 |
| native-handover.mjs | 10 | git handover seam | git/native | del-T7 | 1 |

### src/git (972 lines, excluding main-checkout-delete-guard.mjs): typed transport over `packages/git/rust`

| path | lines | live? | verdict | tests |
|---|---|---|---|---|
| inspect.mjs | 113 | 22 prod; scripts `build-rust-distribution`, `convention-conformance`, `git-one-door-scan`, `lib/git-dir-layout`, `lib/git-ports` | del-T7; scripts repointed (T9-5 build script; F1 the rest) | 5 |
| native.mjs | 15 | 16 prod; 6 scripts (incl. `install-git-hooks`, `event-store/*`) | del-T7 | 11 |
| index.mjs | 35 | prod 0; tests + `scripts/git/{e1-power-cut,e3-bench,p-space-resource}` | del-T7 with the benches (Q3) | 13 |
| git-paths.mjs | 68 | bin, runner, session-host/head-start; `scripts/lib/test-deps.mjs` | del-T7 | 3 |
| config.mjs | 13 | git/index, setup/git-hooks | del-T7 (git-hooks moves in T9-5) | 0 |
| land/recovery/refs/remote/restore/scoped-commit/sync/worktree.mjs | 13–20 each (127 total) | runner/merge, runner/worktree, verbs/merge/approve (L:T7); `scoped-commit` → `scripts/lib/git-ports.mjs` | del-T7 | 0–1 each |

### src/event-store (477), src/config (255), src/convention (279), src/identity (92), src/observe (331), src/util (118)

| path | lines | job | live? | Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| event-store/index.mjs | 5 | public door re-export | 8 prod (state, runner/merge, verbs/events); scripts `event-store/power-loss-driver`, `store-increment-worker`, `regenerate-observe-fixtures` | `packages/event-store/rust` | del-T7 | 10 |
| event-store/native.mjs | 183 | addon Event Store binding | index | same | del-T7 | 2 |
| event-store/maintenance.mjs | 122 | seal/publish lifecycle wrapper | bin (`runWithEventStoreLifecycle`), runner/loop | `apps/fgos/src/invocation_doors.rs`, `packages/event-store/rust/src/lifecycle.rs` | del-T7 | 4 |
| event-store/seal-coalescing.mjs | 69 | seal policy | maintenance, runner/loop, state/consumer-event-gate | event-store crate | del-T7 | 3 |
| event-store/config.mjs | 41 | event-store config section | index, native | `packages/config/rust/src/event_store.rs` | del-T7 | 0 |
| event-store/consumers.mjs | 63 | consumer manifest loader | index, native | event-store crate | del-T7; **`packages/event-store/contracts/consumers.v1.json:8,14,20` name Node `rebuildModule`s** (hard spot) | 1 |
| config/facade.mjs | 127 | config door facade | 14 prod; scripts `git-one-door-scan`, `run-tests` | `packages/config/rust` | del-T7; scripts → F1 | 14 |
| config/yaml.mjs | 130 | the YAML door (addon) | 17 prod; 6 scripts | `packages/yaml-doc/rust` | del-T7; **scripts lose their YAML parser** (Q2) | 17 |
| convention/fgos-file-registry.mjs | 63 | `.fgos/` file names; `fgosDirFromRoot` | 31 prod; `scripts/fgos-session-start-hook.mjs` | `packages/convention/rust` | del-T7 | 24 |
| convention/domain-dirs.mjs | 72 | domain catalog walk | runner/agent-definitions, state/domain-*, workflow | `packages/execution/rust/src/agents.rs` (tiers) | del-T7 | 2 |
| convention/definition-names.mjs | 35 | wf./agent. file names | runner/agent-definitions, workflow/loader | convention contract | del-T7 | 1 |
| convention/identifier-rules.mjs | 38 | identifier rule | definition-names, seat-id; `scripts/project-agents.mjs` | convention contract | del-T7 | 0 |
| convention/convention-client.mjs | 42 | convention check client | prod 0; scripts `doc-health`, `convention-conformance` | `fgos convention check` (native) | del-T9 (T9-4): scripts call the verb | 1 |
| convention/seat-id.mjs | 35 | seat id rule | nobody (prod 0) | `packages/execution/engine/src/unit_run/run.rs:2794` | del-T9 (T9-4) | 1 |
| identity/directory-store.mjs | 15 | identity directory consumer | nobody (prod 0); named in `consumers.v1.json:20` | `packages/identity/rust` | del-T9 (T9-4), with the consumer entry rewritten | 1 |
| identity/identity-mint.mjs | 20 | mint facade | bin, runner/loop, verbs/merge/promote-to-component | identity crate | del-T7 | 3 |
| identity/session-identity.mjs | 60 | writer identity facade | 10 prod (state, runner/merge) | identity crate | del-T7 | 7 |
| observe/invocation-fault-log.mjs | 149 | malformed-call record | bin, friction-client | `packages/observe/rust/src/invocation_fault.rs` (shared vectors) | del-T7 | 4 |
| observe/capped-jsonl-log.mjs | 31 | capped log | approve-fault-log, invocation-fault-log, runner/dispatch/provider-capacity | none (each reader's own) | del-T7 (`p-kmjpeyui2e`) | 1 |
| observe/approve-fault-log.mjs | 41 | approve fault record | verbs/merge/approve | none | del-T7 (`p-kmjpeyui2e`) | 1 |
| observe/friction-client.mjs | 114 | `fgos friction record` client | state/store | `packages/observe/rust/src/friction.rs` | del-T7 | 1 |
| util/normalize-path.mjs | 17 | path shape | bin, runner/frozen-judge, runner/merge | — | del-T7 | 1 |
| util/refuse-symlink.mjs | 42 | symlink refusal | confinement/cleanup, skill-wrappers; scripts `build-rust-distribution`, `run-rust-dev-host` | — | del-T7; the scripts get a copy in `scripts/lib` (T9-5) | 1 |
| util/slug.mjs | 9 | slug | workflow/propose (L:T6) | — | del-T6/T7 | 0 |
| util/store-error.mjs | 41 | StoreError | bin, runner, state/store | — | del-T7 | 3 |
| util/unique-tmp-tag.mjs | 14 | temp suffix | holder-lock, observe, runner, skill-wrappers, state; export script | — | del-T7 | 3 |

### bin/fgos.mjs (3,611 lines)

The legacy entry. It is deleted in T7's last slice. Its non-Work `case` arms, with their owners:

| Arm(s) | Lines | Owner |
|---|---|---|
| `topic` | 1241-1281 | Work store (T7) |
| `doc` | 1282-1406 | Work store (T7); non-native subs |
| `knowledge` | 1407-1533 | T7 |
| `doc-registry` | 1534-1552 | T9-2 delete |
| `compound` | 1553-1623 | T9-2 delete |
| `decision` | 1733-1833 | T7 |
| `decision-index` | 1834-1859 | T7 |
| `context-render` | 1860-1946 | T7 |
| `workflow` | 2053-2169 | T6 |
| `report` | 2210-2222 | T7 |
| `plan-lint` | 2273-2359, plus `renderPlanLintReport` | T9-3 port |
| `rollup` | 2400-2429 | T7 |
| `docs-index` | 2430-2462 | T7 |
| `doc-sources` | 2463-2488 | T9-2 delete |
| `authoritative-match` | 2489-2563 | T9-2 delete |
| `session` | 3219-3309 | T2–T3 |
| `request` | 3310-3331 | T2–T3 |
| `main-checkout-reset` | 3383-3392 | runner/git (T7) |
| `handleHook` | 3460-3496 | `decision-question` T7 per phase-05 N3; delete guard T2–T3 |

The rest of the arms are Work. `main()` (3498-3611) also dies in T7.

## 2. Routes

The callers column comes from `rg -l "fgos <verb>" core domains docs .githooks`, plus scripts, AGENTS.md and apps.

| route (sub) | Node handler | verdict | evidence |
|---|---|---|---|
| `compound` | bin:1553 | **delete (T9-2)**: deprecated, prints its own deprecation | 0 callers (only `apps/fgos/src/help.rs` compat section) |
| `doc-sources` | bin:2463, enduser-index `findSourceCaptureIds`, item-trace | **delete (T9-2)** | 0 callers |
| `authoritative-match` | bin:2489, report/authoritative-match | **delete (T9-2)** | 0 callers |
| `doc-registry` | bin:1534, knowledge-projection | **delete (T9-2)** with `docs/doc-registry.{md,json}` | Generated files are stale (last regenerated `23fb220e30`, 2026-09-15). Only caller is `scripts/knowledge-canary.mjs`; references in `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `docs/platform/governance.md` and `docs/generated/README.md` need the doc door |
| `doc` mark-rendered, move-path, promote, demote, supersede, retire | bin:1282-1406 → store.mjs `*DocStore` | **delete the writer sub-verbs (T9-2)**; the reducers stay to fold old events | 0 callers. Only spec mentions of `move-path` (`docs/platform/work-state/contracts/knowledge-registry.md`) |
| `topic` split, merge, retire | bin:1241 | **delete (T9-2)** | 0 callers. `topic rename` is used only by `scripts/knowledge-bootstrap.mjs` (one-shot bootstrap; delete with it, or keep, per Q1) |
| `doc` reserve, register | bin | T7 (Work store writer) | `core/skills/_shared/write-door.md:68` (only on request), `scripts/knowledge-canary.mjs` |
| `doc` index, locate | native | already Rust | — |
| `knowledge` status, attest, handoff | bin:1407, knowledge-lints/-resolver | T7 (Work store writer) | `write-door.md:41,62`; `core/config-standard/docRegistry.yaml` |
| `topic register` | bin | T7 | `write-door.md`, `fgos-coding-knowledge` |
| `decision` | bin:1733 | T7 | domains/coding (lock-decisions, shaping, knowledge, exploring), AGENTS.md |
| `decision-index` | bin:1834, report/decision-index | T7 (reads Work decisions; writes `docs/decisions/index.md`) | AGENTS.md; `packages/component-authority/rust/src/render.rs:3` copies its contract |
| `docs-index` | bin:2430, enduser-index-generate | T7 | `core/skills/fgos-indexing/SKILL.md:29` |
| `context-render` | bin:1860 | T7 | `domains/coding/skills/fgos-coding-exploring/**` |
| `report` | bin:2210 (`addDecision`) | T7 (a Work item verb) | `fgos-coding-driving`, `fgos-coding-knowledge` |
| `rollup` | bin:2400 | T7 (Work read) | `fgos-routing`, `fgos-coding-shaping` |
| `plan-lint` | bin:2273, capability-plan-lint | **port (T9-3)** → `packages/execution/rust` + `apps/fgos/src/wiring` | `core/skills/fgos-run/SKILL.md:46-48`, `fgos-cook`, `_shared/planning-capability-awareness.md` |
| `hook decision-question` | bin `handleHook` → `src/runner/hook.mjs` → `src/state/decision-question.mjs`; installed by `agent_hooks.rs:45` | T7 per phase-05 inputs (N3, Q1 of phase 1) | hook table rows |
| `hook main-checkout-delete-guard` | `scripts/main-checkout-delete-guard-hook.mjs` | T2–T3 (N3) | hook table |
| `session` write, save; `request` | bin:3219, 3310 | T2–T3 | lead/secretary/supervisor/shaper skills |
| `workflow` | bin:2053 | T6 | — |
| `main-checkout-reset` | bin:3383 | T7 (runner) | 0 callers (possible delete; T7's call) |

After T9, the remaining `legacy-cli` routes are the 50 Work routes plus whatever T6 and T2–T3 have not yet removed. T9 itself retires 4 whole routes (`compound`, `doc-sources`, `authoritative-match`, `doc-registry`), ports `plan-lint`, and removes 9 sub-verbs.

## 3. Door rows and doctor rows

### Door rows with `retiredBy` `261124-1026-harden-next-round#T9`

**agent-hook-table**
- Phase: T9-7, plus T7 for the Node-side reasons.
- Verdict: **keep** (lasting; owner `packages/distribution/rust/src/agent_hooks.rs`).
- What to change:
  - Remove the scripts/lib/mailbox-* entries if Q3 deletes them.
  - Keep `core/skills/instruction-audit/scripts/instruction-audit.mjs` (shipped skill content) and the Rust twins.
  - Rewrite `retiredBy` with no step name: "lasting: agent_hooks.rs owns the table; named twins only".

**canonical-json-bytes**
- Phase: T9 rewrite, T7 deletions.
- Verdict: **keep** (lasting; `packages/canonical-json`).
- What to change:
  - At T7, remove `src/native/door.mjs` and `packages/execution/node-addon/src/canonical_json.rs`.
  - `scripts/lib/release-artifact.mjs` stays allowed as repo tooling. H11 is closed as declined: the producer stays a script, and `release-artifact.mjs:23` gives the reason.

**no-node-from-native-packaging**
- Phase: **T7**, not T9: it needs the payload gone.
- Verdict: **keep as a lasting ban**.
- What to change:
  - At T7-F3, remove the allowed entries: `legacy_exec.rs`, `main.rs`, `invocation_doors.rs`, `gateway_control.rs` (the recursion-guard variable dies; closes `p-265qfonr5w`), `bridge.rs` and `run.rs`.
  - Clear the debt on `init.rs` by deleting `node_version_satisfies` and the preflight (`init.rs:379-400`, `:473-474`).
  - `agent_hooks.rs` stays until every hook kind is native.
  - The row ends with `allowed: []` and no `retiredBy`.

**process-control-signal**
- Phase: T9-7 (script debt), T7 (Node entries).
- Verdict: **keep** (lasting; `packages/process`).
- What to change:
  - Clear the debt `scripts/lib/mailbox-live-confined.mjs` (Q3).
  - Remove `src/holder-lock/index.mjs` and `src/runner/dispatch/provider-credential-probe.mjs` at T7.
  - `scripts/run-rust-dev-host.mjs` and `stress-test-files.mjs` stay as named repo tooling.

**process-facts-proc**
- Phase: T9-7.
- Verdict: **keep** (lasting).
- What to change: clear the same debt; the allowed scripts stay with reasons; `retiredBy` → lasting.

**retired-node-s5-hook-script**
- Phase: T9 (rewrite only).
- Verdict: **keep**.
- Why: it is a Rust legacy marker (`agent_hooks.rs:739`) for installs written before `874f702799` (2026-11-18). It is not Node. Removing it is a packaging choice with no evidence about remote installs (Q4).
- What to change: rewrite `retiredBy` to "goes at the next hook-table marker prune".

### S7-labelled rows assigned here, and the program-close claim

The program close claims four lasting doors. Results:
- `decide-the-lane-of-an-invocation`: **corrected**. It is lasting only while a legacy lane exists.
- `render-cli-help-from-the-manifest`: **confirmed**.
- `classify-a-failed-event-store-child`: **confirmed**.
- `capability-rows-hold-jobs-and-tool-abilities`: **confirmed in part**. The ban is lasting, but its `retiredBy` is the coding-rows stopgap `p-nnbfsrxcss` (P1, runner), which is T7's.

| row | phase | verdict | what to do |
|---|---|---|---|
| decide-the-lane-of-an-invocation | T9-1, then T7-F3 | keep until T7, then **retire** | T9-1 removes `scripts/export-command-selectors.mjs` from `allowed`; `retiredBy` → "lasting while a legacy lane exists". At T7-F3 `native_subcommands`/`route_kind` leave the route table, the job ceases, and the row is deleted |
| render-cli-help-from-the-manifest | T9-1 | **keep** (lasting) | `allowed` = `apps/fgos/src/help.rs` only; drop the generator entry; no `retiredBy` |
| classify-a-failed-event-store-child | T9-6 | **keep** (lasting) | Already Rust-only (`invocation_doors.rs:32`; `events seal|sync` are native child shapes). Drop `retiredBy` |
| capability-rows-hold-jobs-and-tool-abilities | T7 | keep (ban) | `retiredBy` → "lasting ban"; the coding rows go with `p-nnbfsrxcss` in T7 |
| release-source-payload-selection | T9-6 | **keep** (lasting) | The Node twin is gone: the build script asks the host (`scripts/build-rust-distribution.mjs:62-73`, route `source_payload::route_main`, `main.rs:285`). Rewrite `retiredBy` |
| shell-rc-fgos-lines | T9-6 | **keep** (lasting) | `allowed` is Rust-only already. Drop `retiredBy` |
| global-fgos-path-cache | T9-4 | keep | Remove `src/setup/bin-discovery.mjs`; keep `bin_cache.rs` and the shell script; drop `retiredBy` |
| parse-cli-arguments | T7-F1 (T9-5 for the script) | keep (lasting, `cli_args.rs`) | Remove `src/cli/parse-args.mjs` at T7; `scripts/write-test-marker.mjs` gets its own trivial parse (T9-5) |
| record-a-malformed-call | T7-F1 | keep | Remove `src/observe/*`, `src/convention/fgos-file-registry.mjs` |
| start-a-detached-event-store-child | T7-F1 | keep | Remove `src/event-store/maintenance.mjs`; keep `invocation_doors.rs` and `forge-probe.sh` |
| read-the-event-store-config-section | T7-F1 | keep | Remove `src/event-store/config.mjs` |
| locate-and-read-a-project-config-file | T9-6 | keep | `allowed` is all Rust already; drop `retiredBy` |
| read-a-yaml-frontmatter-block | T7-F1 | keep | Remove `src/config/yaml.mjs`; the skill scripts stay (shipped content) |
| write-a-yaml-frontmatter-fence | T7-F1 | keep | Same |
| writer-and-session-id-environment | T9-1 + T7 | keep | Drop the `src/cli/command-registry.mjs` entry once it is a loader (the env names live in manifest JSON descriptions; check whether JSON is scanned). Scripts stay |
| node-rows-bridge | **T7-F2** | **retire** (delete row) | The bridge also serves Work phases. Delete it with `bridge.rs`, `doctor-bridge.mjs`, registrations.mjs and checks.mjs (checks.mjs goes earlier, in T9-4: drop its entry there) |
| doctor-readiness-registry | T7-F2 | keep (lasting, `doctor.rs` + registry JSON) | Clear the debt on registrations.mjs/checks.mjs; drop `retiredBy` |
| verb-manifest-projection | **T9-1** | **retire** (delete row) | `publicManifest` goes; the manifest file is the source |
| take-a-holder-lock-from-node | T7-F1 | **retire** | The Node driver dies; `.githooks/pre-commit` stops importing it |
| join-fgos-onto-project-root | T7-F2 | **retire** | The patterns are JS-only; once the Node entries go, only `scripts/**` (allowed) remains, so the row has no job left |

### Doctor rows

There are 13 rows with bridged owners (`doctor-registry.v1.json`). None is T9's own:
- **T6 (bridge:S6b):** `runner-patterns-config`, `workflow-capabilities-configured`, `seat-binding-dry-bind`, `blind-steps-use-proven-pools`, `workflow-case-binding-sentinel`, `workflow-case-bindings` (+fix).
- **T7 (bridge:S7):** `domain-registry-compiled`, `work-classification-vocabulary`, `work-step-vocabulary`, `work-recorded-conflicts`, `root-drift`, `delivered-not-on-trunk` (one `work-incidents` pointer row per the phase-05 handoff), `worker-slots-ceiling-usable`.

T9's only doctor change is deleting the dead Node body `checkAgentClaimsResolve` and its helpers in `registrations.mjs:574-657` (T9-4). The bridge, `checks.mjs` re-export and body map go at T7.

## 4. Implementation slices

Footprints of slices meant to run in parallel are disjoint. Three things every slice also writes, and every parallel pair must serialize:
- `packages/git/contracts/mutation-census.v1.json`, which lists 524 `.mjs` paths: regenerate it with `node scripts/git-one-door-scan.mjs --write-census`.
- `test/node-files-baseline.txt`.
- `test/suite-baseline.json`.

Run the parallel slices with a census rebase, or land them in sequence.

### T9 slices

**T9-1: the verb manifest becomes host-runtime data**
- **Depends on:** nothing. T6 has closed by then.
- **Footprint:**
  - `src/cli/command-registry.mjs`
  - `src/cli/flag-check.mjs`
  - `scripts/export-command-selectors.mjs` (delete)
  - `packages/host-runtime/contracts/command-route-annotations.json` (delete)
  - `packages/host-runtime/contracts/command-routes.json`: add `retired_flags` for `add`, `submit`, `discover` and `edit`, now at `command-registry.mjs:688,739,778,924`. Fold `operation_id`/`owner_path`/`compatibility_tests` in by hand; they are already there.
  - `apps/fgos/src/routing.rs` and `apps/fgos/src/help.rs`: test modules only.
  - `test/cli/command-registry.test.mjs`, `test/rust-host/command-routes.test.mjs`, `test/cli/fgos-manifest.test.mjs`, `test/rust-host/generate-vectors.mjs`
  - Door files `verb-manifest-projection.yaml` (delete), `decide-the-lane-of-an-invocation.yaml`, `render-cli-help-from-the-manifest.yaml`, `writer-and-session-id-environment.yaml`
  - `docs/platform/host-invocation-routing/spec.md`: a fact through the doc door.
- **Node work:**
  - `command-registry.mjs` keeps only `COMMAND_REGISTRY` built from `command-manifest.json` plus the route fields (`native` ← `route_kind`/`native_subcommands`, `store`, `mutatesStore`, `landsWork`, `eventStoreChild`, `retiredFlags`), along with `declared`, `parseShape` and `isNativeInvocation`. About 60 lines. bin/fgos.mjs is unchanged.
  - Delete `publicManifest` and `export-command-selectors.mjs` (504 lines).
- **Rust tests (new or extended)** move the generator's invariants into Rust:
  - Each route's `accepted_flags`/`subcommand_flags` equals the manifest `parameters` properties ∪ {dir, json, help} ∪ `retired_flags`.
  - A native route has `operation_id` and `owner_path`.
  - No native route has `lands_work`.
  - `native_subcommands` ⊆ the manifest sub-verbs.
  - Already present: route ↔ manifest selector bijection (`help.rs:507`) and manifest = file bytes (`help.rs:461`).
- **Node tests retired:**
  - The generator and drift parts of `test/rust-host/command-routes.test.mjs` move to the Rust tests above, which own them.
  - `test/cli/command-registry.test.mjs` keeps only the loader's projection.
- **Prove:** `cargo test -p fgos routing help`; `run-one test/cli/command-registry.test.mjs`; `… test/cli/unknown-flag-rejection.test.mjs`; `… test/rust-host/command-routes.test.mjs`; `… test/rust-host/help-routes.test.mjs`; `npm test` affected set.
- **Size:** Node about −3,950 (3,504→60, −504, −158 JSON); Rust +~150 test lines; tests about −300.
- **Rollback:** revert the commit. No state outside the tree. `fgos --help --json` bytes are unchanged by construction (the file is not regenerated).

**T9-2: delete the dead knowledge and report surface**
- **Depends on:** T9-1 (manifest files).
- **Footprint:**
  - Arms in `bin/fgos.mjs`: `compound`, `doc-sources`, `authoritative-match`, `doc-registry`, the six `doc` sub-verbs and the three `topic` sub-verbs.
  - `src/report/knowledge-projection.mjs` (delete). Route code only in `src/report/authoritative-match.mjs`: keep `findDuplicateAuthoritativeClaims`.
  - Writer exports in `src/state/store.mjs` (`mark*/promote*/demote*/supersede*/retire*/moveDocPath*Store`, `split/merge/retireTopicStore`). Leave the reducers.
  - `docs/doc-registry.{md,json}` and the docs that cite them (doc door).
  - Manifest + routes JSON entries.
  - `test/report/knowledge-lints.test.mjs` (doc-registry parts), `test/report/authoritative-match.test.mjs`, `test/cli/knowledge-deprecation.test.mjs`, `test/skills/knowledge-canary.test.mjs` (doc-registry step).
- **Routes retired:** 4 whole routes + 9 sub-verbs.
- **Tests:** every retired test's behaviour is removed; say so in the commit. No new Rust.
- **Prove:** `run-one test/report/knowledge-lints.test.mjs`, `test/skills/knowledge-canary.test.mjs`, `test/cli/fgos-manifest.test.mjs`; `cargo test -p fgos help routing`; `node scripts/doc-health.mjs`.
- **Size:** Node about −600; tests about −400.
- **Rollback:** revert. Old events of the removed kinds still fold, so the event-store format is untouched.

**T9-3: port `plan-lint`**
- **Depends on:** T9-1. It can run in parallel with T9-2 if the census and manifest edits rebase.
- **Footprint:**
  - New `packages/execution/rust/src/plan_lint.rs` (the use case: unit blocks, capability annotations, product gates).
  - `apps/fgos/src/wiring/plan_lint.rs` (verb + text renderer) and `apps/fgos/src/wiring/mod.rs`.
  - Delete `src/report/capability-plan-lint.mjs` and the `plan-lint` arm + `renderPlanLintReport` in `bin/fgos.mjs`.
  - The routes JSON entry becomes native.
  - `test/report/capability-plan-lint.test.mjs` → `packages/execution/rust/tests/plan_lint.rs`; `test/cli/plan-lint.test.mjs` → one wiring proof in `apps/fgos/tests/`.
  - The plans file `plans/261114-2051-capability-reads-one-door/reports/equivalence/compare-capability-reads.mjs` imports it: archive note only.
- **Rust reuses** `fgos_execution::unit::validate_unit`, the shipped catalog and the vocabulary (today reached via `node-addon/src/execution.rs:396,1077`), and `fgos-yaml-doc`.
- **Prove:** `cargo test -p fgos-execution plan_lint`; `cargo test -p fgos --test plan_lint`; the exit code stays 1 on a hard finding (`src/cli/verb-exit.mjs`).
- **Size:** Node −910; Rust +~800 (including about 350 of tests); Node tests −~500.
- **Rollback:** revert. No state.

**T9-4: dead and twin setup, convention and identity files**
- **Depends on:** T9-1.
- **Footprint:**
  - Delete `src/setup/{mailbox-limits,checks,bin-discovery}.mjs`, `src/convention/{seat-id,convention-client}.mjs`, `src/identity/directory-store.mjs`.
  - In `src/setup/registrations.mjs`, only `checkAgentClaimsResolve` and its helpers (:574-657).
  - `scripts/doc-health.mjs` and `scripts/convention-conformance.mjs` → `fgos convention check --json`.
  - `scripts/herdr-cockpit-notify.mjs` → the project shim `.fgos/installation/bin/fgos`, or `fgos` on PATH.
  - `src/evolve/iron-law.mjs:39-41`: drop the path rule.
  - `packages/event-store/contracts/consumers.v1.json:20`: make the identity directory consumer registry-only, or point it at Rust. Check the Rust reader first.
  - Door files `global-fgos-path-cache.yaml` and `node-rows-bridge.yaml` (drop the checks.mjs entry).
  - The 7 tests importing `checks.mjs` repoint to `registrations.mjs`.
  - Retire `test/setup/bin-discovery.test.mjs`. The Rust owner is the `bin-discovery-cache` doctor row/fix (`rust:packaging`) and `bin_cache.rs` tests.
- **Prove:** `run-one test/setup/checks.test.mjs`, `test/scripts/doc-health.test.mjs`, `test/evolve/iron-law.test.mjs`; `cargo test -p fgos-distribution bin_cache`; `npm test`.
- **Size:** Node about −500; tests about −250.
- **Rollback:** revert. The consumer manifest is a contract file; check that no installed Rust reads `rebuildModule`.

**T9-5: move repo tooling off `src/` (the T9-owned part)**
- **Depends on:** T9-1 and T9-4. The start-context half depends on T2–T3 naming the host verb for start-context composition.
- **Footprint:**
  - Move `src/setup/{release-targets,release-binary-path}.mjs` → `scripts/lib/`.
  - Copy the 42-line rule of `src/util/refuse-symlink.mjs` into `scripts/lib/` for the two scripts.
  - Give `scripts/write-test-marker.mjs` its own argv read.
  - Move `src/setup/{skill-wrappers,instruction-projections,outside-labels}.mjs` → `scripts/lib/` (build:skills tooling). `composeStart` (`src/session-host/start-context.mjs`) is replaced by the Rust start-context through the host (`apps/fgos/src/wiring/start_context.rs`). `canonicalJson`/`replaceDurably` go through a host verb or script-local code (repo tooling).
  - Move `src/setup/git-hooks.mjs` → `scripts/install-git-hooks.mjs` (see Q5).
  - Update every importing test.
- **Prove:** `npm run build:skills` produces no diff; `run-one test/setup/skill-wrappers.test.mjs`, `test/setup/instruction-projections.test.mjs`, `test/scripts/release-packaging.test.mjs`, `test/rust-host/release-targets.test.mjs`, `test/scripts/install-git-hooks.test.mjs`; `npm test`.
- **Size:** about 1,450 lines moved (not ported); net about −100.
- **Rollback:** revert. The generated AGENTS.md block and ledger must regenerate byte-identically.

**T9-6: packaging hygiene and lasting-door relabel (Rust only)**
- **Depends on:** nothing. It can run in parallel with T9-2 to T9-5 (disjoint).
- **Footprint:**
  - `packages/distribution/rust/src/store.rs` gets `is_store_entry_name` / the entry-kind names; `packages/distribution/rust/src/uninstall.rs:62-64` uses it (H3).
  - Door files `classify-a-failed-event-store-child`, `release-source-payload-selection`, `shell-rc-fgos-lines`, `locate-and-read-a-project-config-file`, `retired-node-s5-hook-script`, `canonical-json-bytes`, `capability-rows-hold-jobs-and-tool-abilities`: rewrite `retiredBy` to lasting or to T7.
  - Rewrite `retiredBy` to name T7 on `no-node-from-native-packaging`, `node-rows-bridge`, `process-*`.
- **Prove:** `cargo test -p fgos-distribution store uninstall`; `run-one test/architecture.test.mjs` (door walk); `grep -l '^retiredBy: "261124-1026-harden-next-round#T9' packages/component-authority/model/doors/*.yaml` prints nothing after T9-7.
- **Size:** Rust +30/−10; YAML only.
- **Rollback:** revert.

**T9-7: frozen mailbox measurement modules (Q3)**
- **Depends on:** the Q3 answer.
- **Footprint (default "delete"):**
  - `scripts/lib/mailbox-behaviour-*.mjs`, `scripts/lib/mailbox-{role-recorder,wake-probe,live-cli}.mjs` (keep it if live-confined stays), `scripts/record-mailbox-hook-fixtures.mjs`, and their `test/scripts/*.test.mjs`. That is about 6,000 lines.
  - Door files `agent-hook-table`, `process-control-signal`, `process-facts-proc` (debt cleared).
  - `scripts/lib/mailbox-live-confined.mjs` (637 lines, imports `src/native/execution-door`, `host-bin`, `process-identity`, `src/runner/dispatch/provider-credential-renewal`): repoint it to `fgos dispatch`/`fgos run` and the process door through the host, or delete it with its test (`test/scripts/mailbox-live-confined.test.mjs`, one of the slow trunk-red files).
- **Prove:** `npm test`; the `test/architecture.test.mjs` door walk.
- **Size:** −6,000 (delete) or −100/+150 (repoint).
- **Rollback:** revert.

### T7-end slices T9 hands over (planned here; they run only after the last Work route)

**F1: delete the low-layer facades, part A**
- Delete `src/native/**`, `src/holder-lock/**`, `src/event-store/**`, `src/config/**`, `src/identity/**`, `src/observe/**`, `src/util/**`, `src/cli/**`: about 6,100 lines, plus their roughly 150 test files. These are behaviours whose Rust owners carry shared vectors (parse-args, invocation-fault, holder-lock borrow, process facts, canonical JSON).
- Repoint:
  - `.githooks/pre-commit:29-32` to the host lock route (`fgos lock`/internal route) and the Rust beacon.
  - `scripts/run-tests.mjs`, `lib/test-deps.mjs`, `lib/test-file-watchdog.mjs`, `run-rust-dev-host.mjs`, `lib/full-suite-queue.mjs`, `git-one-door-scan.mjs` to host verbs or script-local code.
  - The six YAML-reading scripts (Q2).
- Rewrite `consumers.v1.json` `rebuildModule` (hard spot). Close the door rows `take-a-holder-lock-from-node`, `parse-cli-arguments`, `record-a-malformed-call`, `start-a-detached-event-store-child`, `read-*` and `write-a-yaml-*` (Node entries).

**F2: part B**
- Delete `src/git/**` (minus the delete guard, which goes to T2–T3), `src/convention/**`, `src/report/**` remainder, `src/setup/**` remainder (`registrations`, `doctor-bridge`) and `bin/fgos.mjs`.
- Delete `apps/fgos/src/wiring/doctor/bridge.rs` (1,031 lines) and its callers in `dispatch_decide.rs`, `questions.rs` and `init.rs` once T7 owns those phases.
- Door rows: `node-rows-bridge` and `join-fgos-onto-project-root` are deleted; the debt on `doctor-readiness-registry` is cleared.

**F3: the release ships no Node** (packaging; this is where `no-node-from-native-packaging` closes)
- **Release manifest (`packages/distribution/rust/src/manifest.rs`):**
  - Drop `requires.node` (`RequiresInfo.node`, :272-277).
  - Rename `components.legacyNode{root,entry,digest}` → a content payload component `{root,digest}` with no `entry`; update the 13 Rust users of `legacy_node`.
  - Drop `components.nativeAddon` and `validate_native_addon_invariant` (:80-136).
  - Keep reading the old fields as optional, so that `fgctl` can roll back to and verify an older release.
  - Bump the manifest schema version, since the canonical digest changes.
- **fgctl preflight:** delete `node_version_satisfies` and the PATH Node probe (`init.rs:379-400`, :473-474).
- **Host:**
  - `apps/fgos/src/legacy_exec.rs` shrinks to the payload locator (`resolve_payload`). `execute_legacy_cli`, `payload_module_command` and `RECURSION_GUARD_VAR` go, along with their uses in `invocation_doors.rs:15` and `gateway_control.rs:19`; this closes `p-265qfonr5w`.
  - `routing.rs` drops the legacy lane and `route_kind`/`native_subcommands`; delete the row `decide-the-lane-of-an-invocation`.
  - `main.rs:602-607` and `:717`.
  - `apps/fgos/src/wiring/run.rs:159`: the admission peer is T6's.
- **Builder and tooling:**
  - `scripts/build-rust-distribution.mjs` stops staging `bin/` and `src/`, `node_modules` (`stageProductionDependencies`, :126) and the addon (`buildNativeAddon`, :192). It writes no `requires.node`.
  - `scripts/lib/dev-host-manifest.mjs:26-40`.
  - `scripts/lib/git-addon-stage.mjs` (delete).
  - The `packages/execution/node-addon` crate (6,462 lines, delete) and the workspace `Cargo.toml` member.
- **`package.json`:**
  - Drop `bin` (`fgos`, `fgos-runner`) and `engines.node`.
  - `files` drops `bin` and `src`. It keeps `scripts/fgos-shell-integration.sh`: narrow `scripts` to the shell script and any hook script still installed.
  - npm global bin: nothing to change beyond `bin`. `npm install -g` is already retired (`README.md:112`, H14).
- **Keep for one release:** `git_gate.rs:148-180` `runs_fgos` still recognises `node … fgos.mjs` processes of a predecessor release during upgrade.
- **Doctor:** `check_legacy_node_payload_present` (`apps/fgos/src/wiring/doctor/packaging.rs:28,150`) becomes the content-payload row. `active-release-matches-checkout` compares the content payload.

## 5. HARDEN carry-over (DISCUSSION §3 H2, H3)

### H2

| sub-item | verdict | evidence |
|---|---|---|
| entry loads 211 modules | dies with Node removal (T7-F2) | `bin/fgos.mjs` static imports :27-101 |
| doctor 15 s vs 12 s | partly dies with the bridge (T7-F2; every bridged row spawns Node and loads `registrations.mjs`); re-measure at T9 close and T7 close | not measured here (read-only); `bridge.rs:158,190` |
| Node +2,136 | dies with Node removal | — |
| H9b echo fixture in the host-runtime crate | **already fixed** | `test.fixture.echo` appears only in `#[cfg(test)]` modules: `authority_gate.rs:312` (uses at :399-488), `operation_provider_router.rs:144` (:182-212); no echo in `catalog.rs`/`providers` |
| H9c tautological admission gate | **decline here** (Rust-only, not Node; owner deferred 2026-11-18) | `authority_gate.rs:131-147`, `invocation_service.rs:393`; backlog `p-ltwb2h3k6s` (P3, proposed) |
| H9d empty RouterPolicy (bonus) | already fixed | no `struct RouterPolicy` in `packages/host-runtime/rust/src` |
| Node `version` arm | **already fixed** | No `case 'version'` in `bin/fgos.mjs`. The `version` route is native (`distribution.build.show`). The registry entry (`command-registry.mjs:174`) is only the manifest entry, which becomes JSON in T9-1 |
| first-run text in three places | **decline** (no Node; intended copies pinned by a test) | `apps/fgos/src/main.rs:95-111` (comment: "the same three `fgctl` and the README print"), `apps/fgctl/src/help.rs:331`, README |
| `findExecutableOnPath` + four PATH walkers | dies with Node | Node walkers: `src/runner/paths.mjs:168` (T7) and `src/setup/bin-discovery.mjs:61` (T9-4). Rust door: `fgos_process::spawn::resolve_program` (`packages/process/rust/src/spawn.rs`, used at `init.rs:379`) |
| did-you-mean third copy (`p-xtawpgzvjy`) | **already fixed** | backlog row done (`plans/backlog.md:568`); `packages/host-runtime/rust/src/cli_args.rs:11` "the one copy in the Rust tree" |
| doctor row catalog held twice (`p-pvs4go2qei`) | **already fixed** | backlog done (`plans/backlog.md:370`); `scripts/render-doctor-howto-tables.mjs` renders from the registry (door `doctor-readiness-registry`) |
| H11 canonical-JSON producer twin | **close as declined**: the producer is repo tooling and stays a script | `scripts/lib/release-artifact.mjs:23-24`; door `canonical-json-bytes` keeps it allowed (T9-6) |

### H3

| sub-item | verdict | evidence |
|---|---|---|
| 14 MUST fails: UX-01 | declined | owner decision 80 Q5 |
| CMD-08, DOC-02 | closed (settled) | `docs/platform/packaging-distribution/spec.md:197` (exit 4 kept; doctor 0, 1 with `--strict`) |
| CMD-07, UX-14, CFG-01/03, UPD-01/PRN-04, INS-15, ONB-09/TST-04 | decline in this program | They are feature ideas (RUL104: not "better, not bigger"); they stay in the owner-ideas list of `plans/reports/closing-261112-1817-harden-packaging-distribution.md`. `config` has no `edit`; there is no `paths` route |
| INS-04 residual | closed | `p-g3erqtmmib` done (`plans/backlog.md:523`) |
| RS-03 (no LTO) | declined | measured: build 2.35× slower, start-up unchanged (same report) |
| `is_store_entry_name` | **needs a slice (T9-6)** | still absent; `packages/distribution/rust/src/uninstall.rs:62-64` and `store.rs:227-297` each name `releases`/`quarantine`/`installs` |
| `setup` pieces of D2 | **already fixed** | no `setup` route in `command-routes.json`; config moved to `fgos init`; hooks via `npm run setup:hooks`; rc line via `rc_lines.rs` |
| `doctor-bridge.mjs` goes with the last bridged row | T7-F2 | §3: the bridge also serves Work phases |

## 6. Verb manifest: who owns it when Node goes

- **Today:**
  - `src/cli/command-registry.mjs` (3,504 lines of JS literal) is the authoring source.
  - `scripts/export-command-selectors.mjs` (504) projects it. With `command-route-annotations.json` (35 selectors' `operation_id`, `owner_path`, `subcommands`) it writes:
    - `packages/host-runtime/contracts/command-manifest.json` (7,367 lines, the exact bytes of `fgos --help --json`);
    - `command-routes.json` (1,998 lines).
  - Rust embeds both at compile time: `routing.rs:22,76` and `help.rs:17,30`. Drift is checked by `checkCommandRoutes`/`checkCommandManifest` in Node tests.
- **What only the registry holds:**
  - `native`, which is already projected as `route_kind`/`native_subcommands`.
  - `store`, `mutatesStore`, `landsWork` and `eventStoreChild`, already projected in routes.
  - `retiredFlags`, which the routes do not carry separately: they are folded into `accepted_flags` for native routes only.
  - So the two JSON files hold everything except `retired_flags` of four Work verbs.
- **End shape (recommended):**
  - The two checked-in JSON files are the source, edited by hand, owned by `host-runtime`. The component model already says it owns "route, manifest and annotation contracts".
  - The annotations file is folded into routes and deleted.
  - The generator's invariants become Rust unit tests next to their readers, in `routing.rs` and `help.rs` `#[cfg(test)]`.
  - Not a Rust table: the manifest is a public JSON contract whose bytes are the `--help --json` output, so a data file stays the one source and is also readable by tools.
- **When:** T9-1, first slice of T9.
  - T7's route flips then become data edits (`route_kind` → native, `operation_id`, `owner_path`), checked by Rust.
  - Node reads the JSON through a 60-line loader until bin/fgos.mjs dies.
- **At T7-F3**, when no legacy lane remains, the route record drops `route_kind`, `legacy_payload` and `native_subcommands`, and the lane row is deleted.

## 7. Scripts and harnesses importing `src/` (each must be repointed before `src/` is deleted)

| script | needs | verdict | slice |
|---|---|---|---|
| .githooks/pre-commit | holder-lock/index, driver, native/host-bin-path, runner/main-checkout-activity | the host lock route (`fgos lock` / internal route) + host for the beacon | T7-F1 |
| scripts/export-command-selectors.mjs | cli/command-registry, flag-check, util/unique-tmp-tag | delete | T9-1 |
| scripts/build-rust-distribution.mjs | bin/fgos.mjs (path), git/inspect, git/native, setup/release-{binary-path,targets}, util/refuse-symlink | `scripts/lib` copies; git reads through the host source-payload route (already used, :62); stop staging Node | T9-5 + T7-F3 |
| scripts/package-release-assets.mjs, ci-asset-server.mjs, lib/release-artifact.mjs | setup/release-targets | `scripts/lib/release-targets.mjs` | T9-5 |
| scripts/build-skill-wrappers.mjs | setup/skill-wrappers | `scripts/lib` | T9-5 |
| scripts/install-git-hooks.mjs | setup/git-hooks, git/native | own code (Q5) | T9-5 |
| scripts/git-one-door-scan.mjs | config/facade, git/inspect, setup/git-hooks | host verbs (`fgos config show --json`, `fgos git status --json`) or script-local | T7-F1 |
| scripts/doc-health.mjs | convention-client, native/host-bin | `fgos convention check --json` via PATH/shim | T9-4 |
| scripts/convention-conformance.mjs | convention-client, git/inspect | same + `git` read | T9-4 |
| scripts/herdr-cockpit-notify.mjs | setup/bin-discovery | shim/PATH | T9-4 |
| scripts/write-test-marker.mjs | cli/parse-args | own parse | T9-5 |
| scripts/run-tests.mjs, lib/test-deps.mjs, lib/test-file-watchdog.mjs, run-rust-dev-host.mjs | config/facade, native/door, process-identity, stop-processes-inside, git/git-paths, util/refuse-symlink | host verbs (`fgos dispatch`/process door through the host) or script-local | T7-F1 (test runner; high care) |
| scripts/lib/full-suite-queue.mjs | holder-lock/index | host lock route | T7-F1 |
| scripts/lib/git-addon-stage.mjs, lib/dev-host-manifest.mjs | native/door, bin/fgos.mjs | delete / payload component | T7-F3 |
| scripts/check-decision-supersession.mjs, identity-ids-unique.mjs, lib/git-spawn-match.mjs, plan-contract-check.mjs, project-agents.mjs, knowledge-canary.mjs | config/yaml (+ others) | **Q2**: no YAML parser once the addon goes | T7-F1 |
| scripts/plan-contract-check.mjs | + portfolio/plan-sections, native/host-bin | portfolio (other layer) | T7 |
| scripts/project-agents.mjs | runner/*, session-host/start-context, convention/identifier-rules | runner/T7 | T7 |
| scripts/fgos-session-start-hook.mjs (`.claude/settings.json:162`) | convention/fgos-file-registry, runner/paths | `fgos convention path --json`, or delete if the session-rotation start hook covers it | T7-F1 |
| scripts/decision-question-hook.mjs | runner/hook | T7 (N3) | T7 |
| scripts/main-checkout-delete-guard-hook.mjs | git/main-checkout-delete-guard | T2–T3 | T2–T3 |
| scripts/event-store/{power-loss-driver,store-increment-worker,settle-host-proof,v-spawn-bench}.mjs, regenerate-observe-fixtures.mjs | event-store, git/native, state/* | retire the benches or repoint to `fgos events` | T7-F1 (Q3) |
| scripts/git/{e1-power-cut,e3-bench,p-space-resource}.mjs | git/index, holder-lock, runner/merge | retire the benches (measurements recorded) or repoint | T7-F1 (Q3) |
| scripts/lib/{git-ports,git-dir-layout}.mjs | git/inspect, native, scoped-commit, runner/worktree | T7 | T7 |
| scripts/lib/mailbox-live-confined.mjs, record-mailbox-hook-fixtures.mjs | native/*, runner/dispatch, terminal-control/client | T9-7 (Q3) | T9-7 |
| scripts/knowledge-bootstrap.mjs, measure-verify-cost.mjs, probe-storytelling-material.mjs, verify-fanout-overlap.mjs, check-decision-citation-drift.mjs, check-locked-decisions-heading-drift.mjs, build-domain-registry.mjs | state/*, intake/plan, retrospective-doors | T7 (Work) | T7 |
| domains/coding/harness/enrich-and-validate-contract.mjs | runner/dispatch/runner-config-error, runner/paths, state/domain-registry | T7 / domain | T7 |
| docs/**, archive/**, plans/** proof drivers, dogfood-fixture test (spawn `bin/fgos.mjs`) | bin/fgos.mjs | frozen history: no repoint; exclude from checks | — |

## 8. Hard spots and questions

- **Q1 (owner): Work-coupled knowledge/report verbs.**
  - Recommended default (A): `knowledge`, `topic register`, `doc reserve|register`, `decision`, `decision-index`, `docs-index`, `context-render`, `report` and `rollup` move with T7. They read/write the Work view through `src/state/store.mjs`, and the only Rust Work reader is read-only.
  - (B) T9 ports the read-only ones (`decision-index`, `docs-index`, `rollup`) on `WorkSource::read_state_json` (`packages/work-state/rust/src/work_source.rs:88`) now. Cost: a reader of a view decision 78 may reshape.
  - Also asked: keep `scripts/knowledge-bootstrap.mjs` (`topic rename`)?
- **Q2 (owner/tooling): scripts lose their YAML parser.**
  - `src/config/yaml.mjs` is the one YAML door (`yaml-parser-loads` row). Once the addon is gone, six scripts need YAML.
  - Options: (A, recommended) a host verb that already parses (for example `fgos config`/`fgos authority model --json` for model YAML) where one fits, and otherwise one JSON conversion; (B) a single dev-dependency parser in `scripts/lib/yaml.mjs` as the repo-tooling door, with the door row amended.
- **Q3 (owner): frozen measurement harnesses.**
  - These are the mailbox behaviour/live modules (about 6.4k lines), the git and event-store benches and the power-cut drivers.
  - Recommended: delete, since their measurements are recorded and frozen. Keep `mailbox-live-confined` only if it is a live proof the owner wants, repointed through the host.
- **Q4 (packaging):** when to drop the `dispatch-decide-hook.mjs` legacy marker (`agent_hooks.rs:739`). There is no evidence about remote installs. Default: keep it, without a step name.
- **Q5:** `npm run setup:hooks` needs `core.hooksPath` set through the Git one door (`RepositoryConfig::ensure_hooks`, `packages/git/rust/src/lib.rs:528`), but no host verb exposes it.
  - Doctor row `main-checkout-hook-wired` (rust:git) has no fix.
  - Choices: add a doctor fix (a new mechanism, owner pick), or a census-declared `git config` in the script.
- **Release manifest compatibility (T7-F3):**
  - New `fgctl` must still verify and roll back to older manifests with `legacyNode`, `nativeAddon` and `requires.node`, so read them as optional.
  - The canonical digest of new manifests changes, so the schema version must be bumped.
  - `git_gate.rs:148-180` must keep matching `node … fgos.mjs` predecessor processes for at least one release.
- **Byte-compatible state:**
  - `command-manifest.json` = `fgos --help --json` (`help.rs:461`).
  - `invocation-faults.jsonl` (shared vectors `invocation-fault-vectors.json`).
  - The event-store consumer manifest `consumers.v1.json` (`rebuildModule` names Node modules at :8,14,20; who reads it once Node goes must be settled in T7-F1).
  - The projection ledger `.fgos/installation/projections/ledger.json` and the managed AGENTS.md block (T9-5 must regenerate byte-identically).
  - Old event kinds of deleted writer verbs must keep folding (T9-2).
- **Cross-layer couplings:**
  - `bin/fgos.mjs` is shared by every layer: arms are edited in phase order only.
  - `src/setup/registrations.mjs` holds T6 and T7 bodies.
  - `src/evolve/iron-law.mjs:41` names `bin-discovery.mjs`.
  - `.githooks/pre-commit` imports `src/runner/main-checkout-activity.mjs` (T7).
  - `instruction-projections.mjs` imports `src/session-host/start-context.mjs` (T2–T3).
  - The Rust `doctor/bridge.rs` is used by `dispatch_decide.rs`, `questions.rs` and `init.rs` (Work phases).
  - `packages/git/contracts/mutation-census.v1.json` (524 `.mjs` paths), `test/node-files-baseline.txt` and `test/suite-baseline.json` change in every slice, so parallel slices must rebase them.
- **Phase-4 Verify text needs correcting:**
  - Move `no-node-from-native-packaging` and `node-rows-bridge` to T7 (§0.3).
  - `decide-the-lane-of-an-invocation` is not lasting past T7 (§3).
