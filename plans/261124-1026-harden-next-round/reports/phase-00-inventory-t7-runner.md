# T7 Work, part B: runner top level and the merge verbs (inventory)

Input to phase 0 (2026-12-14), written by a read-only inventory agent on `74d843425c`. `run-one <file>` is the one-file test door defined in `phase-00-recount.md`. The decisions that settle its open questions are in `phase-00-recount.md` §6; where they differ, §6 wins.

Tree: worktree `forgent-worktrees/261124-1026-harden-next-round` at `74d843425c` (= origin/main). Read only. Line counts are `wc -l`.
Scope: `src/runner/*.mjs` (33 files, 10,367 lines), `src/verbs/merge/*.mjs` (8 files, 1,845 lines), `src/state/decision-question.mjs`
(159), the `bin/fgos.mjs` arms of the routes below (~950 lines incl. arm-only helpers), `bin/fgos-runner.mjs` (160, noted only).

## 0. The central fact for decision 78 (read first)

1. **The frozen Work store has no live writer outside its own verbs.** Plan `261125-2137-domain-agnostic-item-component` (set A, `done`
   2026-12-14) made the Rust record (`packages/work-item`, `fgos backlog`) the item authority (criterion 8a). Its phase-10 report, step 3
   (`plans/261125-2137-.../reports/phase-10-retire-work-authority.md`): "No portfolio flow writes it"; the remaining writers are the
   gateway bindings (row 54), set B's runner (`loop.mjs`, `claim-port.mjs`, `work-dispatch.mjs`, `fanout-batch.mjs`, `merge.mjs`,
   `attestation-guard.mjs`), set C's frontier, and "Work's own verbs (`approve`, `merge`, `review`, `reject`, `catchup`,
   `promote-to-component`, ...): these are the frozen store's own CLI and are retired with it by the last of sets A, B, C". The
   frozen-work triage (`reports/frozen-work-triage.md`) closed 88 items as "frozen Work store machinery (claim, return/approve/merge,
   runner loop, merge-loop skill)" because that machinery is retiring.
2. **Set B already owns deleting half of this scope.** Plan `261205-1429-workflow-chaining-by-declared-artifacts` (draft; footprint
   `src/runner/**`, `bin/fgos-runner.mjs`, `test/runner/**`, `domains/coding/**`) phase 4 deletes `fanout-batch.mjs`; phase 8 ("Cut 2",
   parked on its phases 3, 4, 7) deletes `loop.mjs`, `bin/fgos-runner.mjs`, `operation-choice.mjs`, `work-dispatch.mjs`, the pools and
   the `work-driver` row after a harvest report (phase 2). Every other module in my scope is imported, directly or through `merge.mjs` ->
   `approve.mjs`, by `loop.mjs` (graph.json `prod` lists), so **no deletion slice below can land before set B phase 8**, unless T7 takes
   that phase over.
3. **Native doors already do the jobs** (rows in section 2): plan/discussion claim (`fgos backlog claim`), row status (`fgos backlog
   set`), isolation (`fgos worktree create|remove`), verify-then-merge under a slot with gates (`fgos land`, `land.gates`), main catch-up
   (`fgos land --catch-up`), stale-index repair (`fgos resync-worktree`). The invocation shell (root, store admission, fault record, Event
   Store lifecycle) is already native in `apps/fgos/src/invocation_doors.rs`; the Node shell is a twin that dies with the payload.
4. **What has no native door**: the Iron Law at merge (no `iron` in `packages/supervision`, `packages/git`, `apps/fgos`), a human
   approve/reject of one item's merge (today only through the gateway/dashboard), `main-checkout-reset`, and the `decision-question`
   hook verdict.

**Recommended verdict for Work part B: delete, do not port.** Port only three small jobs (section 4, slices S3, S4, S5): resulting port
about **+450 Rust lines + ~350 Rust test lines** against **about -13,300 Node lines** in scope (runner top 10,367 + merge verbs 1,845 +
bin arms ~950 + `bin/fgos-runner.mjs` 160; minus the files that die only with other layers' importers) and about **-25,000 Node test
lines**. The human approve touch point and the Iron Law, if the owner keeps them, are rebuilt on the gate door bound to `fgos land`
(plan 261030 reshaped), not ported from `approve.mjs`.

## 1. File table

Legend: **SetB** = deleted by plan 261205-1429 (phase 4 or 8); **last-importer** = an adapter over an existing Rust door, deleted when
its last importer in another layer moves (final payload slice S6). Tests = test files importing the module (rg over `test/`; the
`test/node-files-baseline.txt` and `test/architecture.test.mjs` list entries are not counted).

| path | lines | job | live? (callers) | existing Rust owner | verdict | tests |
|---|---|---|---|---|---|---|
| src/runner/agent-definitions.mjs | 268 | read/validate agent definition files across tiers, pin persona | `src/session-host/head-start.mjs:396`, `src/workflow/case-start.mjs:16`, `src/setup/registrations.mjs:30`, `agent-roster.mjs`, `scripts/project-agents.mjs:38` | `packages/execution/rust/src/agents.rs` (`list`, `read_definition`, `shape_problem`), `apps/fgos/src/wiring/unit_run_host/persona.rs::resolve_agent_definition`, verb `fgos agents` | delete (last-importer; script reads `fgos agents --json`) | 4: agent-definitions, setup/packaged-definitions, workflow/workflow-loader-persona-scope, helpers/packaged-definitions |
| src/runner/agent-roster.mjs | 134 | task-spec -> agent type for Work dispatch | `work-dispatch.mjs` only | none needed | delete (SetB) | 1: agent-roster |
| src/runner/anti-loop.mjs | 256 | visit count / miss breaker of the Work loop | `loop.mjs`, `claim-port.mjs`; `bin/fgos.mjs:94` import is dead (no call) | none (Workflow budgets) | delete (S1, after SetB) | 3: anti-loop, loop-discovery-capture-watch, state/fsm |
| src/runner/attestation-guard.mjs | 83 | check the dispatch attestation of `fgw/<id>` at return/approve | `bin` return (`:2829`), `loop.mjs`, `approve.mjs:58` | none (run-supervisor attests runs its own way) | delete (S2b) | 1: attestation-guard |
| src/runner/capability-config.mjs | 154 | read `runner.capabilities` fields | `bin` plan-lint (`:2301`), `runner/execution/legacy-seat-read.mjs` (part A), `operation-capability.mjs`, `setup/registrations.mjs`, `setup/seat-binding-checks.mjs` (S6b doctor), `workflow/propose.mjs` (T6) | `packages/execution/rust/src/seat_resolver/capability.rs`, `runner_config/` | delete (last-importer) | 2: capability-config, state/domain-registry-compiled |
| src/runner/claim-liveness.mjs | 88 | is a frozen runtime claim stale | `bin` unclaim (`:3362`), `claim-port.mjs` | `fgos backlog claim` refs (`apps/fgos/src/wiring/backlog_door.rs`) | delete (S1) | 1: claim-liveness |
| src/runner/claim-port.mjs | 266 | claim a frozen item: runtime claim, `doing`, outcome, optional worktree | `bin` take/pick (`:87`), `loop.mjs` | `fgos backlog claim` + `fgos worktree create` (`packages/execution/checkout/src/work_create.rs`) | delete (S1) | 3 + harness: claim-port, claim-lock-window, concurrent-claim-eventlog-loss |
| src/runner/fanout-batch.mjs | 214 | script entry of `fgos-fanout` batches | no src importer; `node src/runner/fanout-batch.mjs` in `core/skills/fgos-fanout/SKILL.md:79` | `fgos workflow start --units` | delete (SetB phase 4) | 2: fanout-batch-runner-commit, work-path-case-admission |
| src/runner/frozen-judge.mjs | 101 | flag judge-file and out-of-footprint paths at return | `bin` return (`:75`) | footprint check at land (`footprint-change-refused`, `packages/write-scope`) | delete (S1) | 1: frozen-judge |
| src/runner/github-adapter.mjs | 217 | `gh` PR create/view/merge | `review.mjs`, `approve.mjs` (`--github` only); no skill passes `--github` | none | delete as unused (S2a) | 2: github-adapter, git/github-adapter-contract |
| src/runner/goal-check.mjs | 205 | run an item's verify and invariant checks under a borrowed lock | `bin` return, `loop.mjs`, `merge.mjs`, `approve.mjs:55` | `land.gates` (`packages/supervision/rust/src/land.rs`, `packages/git/rust/src/land.rs`) | delete (S2b) | 2: goal-check, git/one-door |
| src/runner/hook.mjs | 86 | `fgos hook decision-question`: payload normalizer (standard/agy) + answer | `bin` `handleHook` (`:3463`), `scripts/decision-question-hook.mjs`; registered at `.claude/settings.json:126`, codex hooks (doctor row `:297`) | pattern: `apps/fgos/src/wiring/questions_hook.rs` (405), hook table `packages/distribution/rust/src/agent_hooks.rs` | port -> `apps/fgos/src/wiring/` + `packages/questions/rust` (S4) | 1: scripts/decision-question-hook |
| src/runner/iron-law-gate.mjs | 71 | Iron Law over an item's diff | `approve.mjs`, `merge.mjs` (verb), `sync-root.mjs` | none | EXCLUDED (plan 261030 phases 04/06); delete in S2b after the council answer | 0 |
| src/runner/loop.mjs | 1,743 | Work runner loop | `bin/fgos-runner.mjs`, `bin`, `intake/discovery.mjs`, `intake/plan.mjs`, `state/discover-pool.mjs` | Workflow case engine + supervision | delete (SetB phase 8) | 12 (loop/*, loop, loop-rununit, lock, operation-choice, e2e/domain-aware-stage-literals, evolve/iron-law, intake/discovery) |
| src/runner/main-checkout-activity.mjs | 122 | main-checkout activity beacon | `.githooks/pre-commit:32`, `bin` return/cleanup (`clearBeaconIfOwn`) | none | **T2-T3's** (note only); S1 removes the `return` call | 5 |
| src/runner/main-checkout-reset-guard.mjs | 158 | safe `git reset --hard` of the main checkout | `bin` main-checkout-reset (`:82`) | `packages/git/rust/src/restore.rs` (`preview_restore`/`apply_restore`), holder-lock main-checkout mutex | port -> `apps/fgos/src/wiring/main_checkout_reset.rs` (S3, shared with T2-T3) | 1: main-checkout-reset-guard |
| src/runner/merge.mjs | 1,214 | Work Land of runner items, catch-up, review diff, clean-tree, cleanup merged branch, Land ack/release | 6 merge verbs, `loop.mjs`, `promote-engine.mjs`, `iron-law-gate.mjs`, `main-checkout-reset-guard.mjs`, `bin` (return helpers `:78`; `cleanup` verb `:1210`; shell `releaseRecordedLand` `:3562`), `scripts/git/e3-bench.mjs:324` | `fgos land` (`packages/git/rust/src/land.rs`, `packages/supervision/rust/src/land.rs`) | delete (S2b) | 13 (merge, merge-land, merge-quoted-paths, merge-target-slot-multiprocess, land-vs-manual-commit, direct/merge-gate, ...) |
| src/runner/operation-capability.mjs | 31 | derive an operation's capability | `work-dispatch.mjs` | none | delete (SetB) | 0 |
| src/runner/operation-choice.mjs | 2,464 | Work stage operation choice | `loop.mjs`, `verbs/state/step.mjs` | Workflow engine | delete (SetB phase 8) | 6 (operation-choice 5,487 lines, driver-rununit, ...) |
| src/runner/paths.mjs | 274 | invocation root, main checkout, logs, skill/task-spec/content roots | `bin:62` shell, 14 src importers in other layers (observe, setup, state, intake, verbs/state, convention), `scripts/fgos-session-start-hook.mjs:11`, `domains/coding/harness/enrich-and-validate-contract.mjs` | `packages/git/rust/src/invocation_root.rs`, `driver.rs::main_checkout_root`, convention | delete (last-importer) | 8 |
| src/runner/promote-engine.mjs | 91 | retarget a member branch into a root | `promote-to-component.mjs` | none | delete as unused (S2a) | 2 |
| src/runner/promote-preflight.mjs | 76 | read-only preflight of a retarget | `promote-engine.mjs` | none | delete as unused (S2a) | 1 |
| src/runner/prompt-templates.mjs | 105 | Work dispatch prompt templates | `work-compat.mjs`, `work-dispatch.mjs` | execution prompt templates (row `operation-prompt-templates-valid`, rust:execution) | delete (SetB) | 1 |
| src/runner/recovery.mjs | 198 | loop error class -> action | `loop.mjs` | none | delete (SetB) | 2 |
| src/runner/repo-locks.mjs | 53 | `withMainCheckout` lock helper | `merge.mjs`, `main-checkout-reset-guard.mjs` | `packages/holder-lock/rust` | delete with the later of S2b/S3 | 7 (repo-locks-multiprocess, worktree-admin-multiprocess, merge, workflow/propose-classify, ...) |
| src/runner/rigor.mjs | 22 | rigor vocabulary | `capability-config.mjs`, `work-dispatch.mjs`, `state/work.mjs`, `scripts/project-agents.mjs:33` | execution seat resolver / config schema | delete (last-importer) | 3 |
| src/runner/root-affinity.mjs | 106 | loop root ownership | `loop.mjs` | none | delete (SetB) | 1 |
| src/runner/stray-writes.mjs | 71 | warn on writes outside the workspace | `work-dispatch.mjs` | confinement (execution) | delete (SetB) | 0 |
| src/runner/work-compat.mjs | 206 | Work executor/capability compat, prompt build | `operation-choice.mjs`, `work-dispatch.mjs` | none | delete (SetB) | 2 |
| src/runner/work-dispatch.mjs | 524 | Work worker spawn | `loop.mjs`, `operation-choice.mjs`, `fanout-batch.mjs`, `src/setup/doctor-bridge.mjs:170` (`workHint`) | execution run door | delete (SetB phase 8); the doctor-bridge hint goes with the bridge (T9/S6b) | 6 |
| src/runner/worker-log.mjs | 111 | worker log append | `loop.mjs`; `bin:56` import is dead | none | delete (SetB; drop the dead bin import) | 2 |
| src/runner/worktree.mjs | 558 | Node adapter over the Git and checkout doors (create/remove/inspect, `admitStoreAccess`, trunk, attestation capture) | `bin:86` shell + Work arms; 22 prod importers incl. `workflow/unit-handoff.mjs` (T6), `verbs/state/move.mjs` (part A), `setup/registrations.mjs:41`, `scripts/lib/git-ports.mjs:11` | `packages/git/rust` (`worktree.rs`, `store_admission.rs`, `invocation_root.rs`), `packages/execution/checkout` (`work_create.rs`, `work_remove.rs`) | delete (last-importer) | 18 (worktree 1,033 lines, ...) |
| src/runner/write-queue.mjs | 97 | loop write queue | `loop.mjs` | none | delete (SetB) | 1 |
| src/verbs/merge/approve.mjs | 880 | `fgos approve`: merge `fgw/<id>`, verify, Iron Law, status | `bin:3086`, `merge.mjs` (runner), `verbs/merge/merge.mjs`; gateway MCP `approve_work` (`apps/fgos-gateway/src/mcp.rs:350`), REST (`gateway.rs:1067`) | `fgos land` | delete as superseded (S2b; waits for plan 261030 answer) | approve, approve-leaf-and-worktree, approve-fixtures, direct/fgos-merge, direct/merge-gate, cli/fgos-approve, post-merge 1-4, iron-law-gate, e2e/self-improve-loop |
| src/verbs/merge/catchup.mjs | 132 | merge target into a blocked item's branch, re-verify, land | `bin:3189` | `fgos land --catch-up` (main), `fgos resync-worktree`, lead rebase | delete as superseded (S2a) | 1: catchup |
| src/verbs/merge/iron-law-level.mjs | 58 | read `ironLaw.level`, record skip/ack | approve, merge, sync-root (setup/registrations only cites it in a comment, `:1033`) | none | EXCLUDED; delete in S2b | 0 |
| src/verbs/merge/merge.mjs | 191 | `merge list|next` | `bin:2360`; herdr `packages/herdr-fgos-common/rust/src/fgos.rs:443` (merge-list box, `herdr-dashboard/src/ui.rs:542`) | supervision admission/land order | delete as superseded (S2b) | direct/fgos-merge, cli/fgos-merge*, merge-next-* |
| src/verbs/merge/promote-to-component.mjs | 158 | converge N siblings into a root | `bin:3145`; no skill/doc caller | none | delete as unused (S2a) | direct/fgos-merge, direct/merge-gate |
| src/verbs/merge/reject.mjs | 23 | awaiting-approval -> todo with reason | `bin:3182`; gateway MCP `reject_work` (`mcp.rs:358`), REST (`gateway.rs:1083`) | `fgos backlog set --status` | delete as superseded (S2a) | direct/fgos-merge |
| src/verbs/merge/review.mjs | 114 | show an item's diff/trace; `--github` PR | `bin:3070`; only a mention in `core/skills/_shared/catchup-self-recovery.md:49` | none needed (`git diff`; review = `fgos run --capability review`) | delete as unused (S2a) | direct/fgos-merge, cli/fgos-review-pr-precedence |
| src/verbs/merge/sync-root.mjs | 289 | merge `fgw/<root>` into its target | `bin:3118`, verb merge.mjs | `fgos land` (branch land onto a target) | delete as superseded (S2b) | direct/fgos-merge, direct/merge-gate |
| src/state/decision-question.mjs | 159 | five-part decision-question text check | `hook.mjs`, `state/status-fsm.mjs` (`fgos ask` validator), `intake/plan.mjs`, `intake/discovery.mjs` | `packages/questions` checks structured parts (`questions-input.v1.json`, refusal `parts-incomplete`), not free text | port the text check into `packages/questions/rust` (S4); the Node file goes with its last Node caller (part A's `ask`/intake) | 1: state/fsm |

`bin/fgos.mjs` arm-only helpers (all used only by these routes, checked with grep): `isWorkingTreeClean`, `commitsSince`,
`changedFilesSince`, `excludeIronLawEvidence`, `excludeFgosPaths`, `excludeDocsRefResearch`, `ghCommandOpts`, `lockErrorToStoreError`,
`parseWaitFlags`, `parseMergeClusterOptions`, `resolveVerifyTimeoutMs`, `assertNoPriorBlockedOutcome` (lines 141-397, 625-633).
Dead imports today: `appendWorkerLog` (`:56`), `visitCount` (`:94`), `detectTrunk` (`:86`).

## 2. Routes

Callers: `rg -l "fgos <verb>\b" core domains .claude docs/how-to .githooks scripts`, plus Rust callers.

| route | Node handler | native neighbour and semantic comparison | callers left | verdict |
|---|---|---|---|---|
| take | `bin:2564-2663`, `claim-port.mjs` | Claims a frozen item on the main checkout (runtime claim, `doing`, `headAtTake`). Native `fgos backlog claim` claims a plan/discussion as a ref on origin; a row's status is `fgos backlog set`. The frozen store is no item's authority (set A 8a). | skills: `core/skills/fgos-routing/SKILL.md:90,229`, `core/skills/fgos-lock-fence`, `core/task-specs/{fgos-routing,fgos-lock-fence}.md`, `domains/coding/skills/fgos-coding-driving/references/loop-mechanics.md`, `.claude/skills/fgos-lock-fence`; gateway MCP `take_work` (`mcp.rs:337`), REST (`gateway.rs:1053`) | delete as superseded by `backlog claim` / `backlog set` |
| pick | `bin:2665-2732`, `claim-port.mjs` | take + `fgw/<id>` worktree. Native: `fgos backlog claim` + `fgos worktree create` | `domains/coding/skills/fgos-coding-{driving,implement,shaping}`, `core/task-specs/fgos-lock-fence.md`; `.githooks/pre-commit:825` names it in a refusal text | delete as superseded |
| return | `bin:2734-3069` (336 lines), goal-check, frozen-judge, attestation-guard | Runs the item's verify, moves to `awaiting-approval`/`blocked`. Native: verify belongs to `fgos land` gates and `fgos release check --worktree`; a plan's done is the land (L9) | `domains/coding/{skills,task-specs}` (implement, driving, validating, planning refs), `core/skills/fgos-routing`, `core/skills/_shared/coding-worker-contract.md`, `core/task-specs/fgos-routing.md`, `scripts/measure-verify-cost.mjs:337` (comment); gateway `return_work` (`mcp.rs:344`, `gateway.rs:1060`) | delete as superseded |
| unclaim | `bin:3332-3376` | Releases a stale frozen runtime claim. Native: `fgos backlog claim --release --reason` | none | delete as unused |
| approve | `bin:3086-3106`, `approve.mjs` | Merges `fgw/<id>` to main with verify + Iron Law + status. Native `fgos land` merges a branch under the merge slot with `land.gates`; **no Iron Law and no per-item human approval** there | `core/skills/fgos-fanout/**` (auto-approve leaves), `core/skills/fgos-lock-fence`, `domains/coding/skills/fgos-coding-planning/references/bootstrap-and-lane.md`, `core/task-specs/{fgos-fanout,fgos-lock-fence}.md`; gateway `approve_work` | delete as superseded by `fgos land`; Iron Law/human approve = council answer on plan 261030 (section 5) |
| review | `bin:3070-3084`, `review.mjs` | Read-only diff/trace; `--github` PR. No user | `core/skills/_shared/catchup-self-recovery.md:49` (mention) | delete as unused |
| reject | `bin:3182-3188`, `reject.mjs` | awaiting-approval -> todo. Native `fgos backlog set --status` | gateway `reject_work` (`mcp.rs:358`, `gateway.rs:1083`), `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml:457` | delete as superseded |
| merge (list, next) | `bin:2360-2388`, verb `merge.mjs` | Rank awaiting-approval items, approve the top. Native: supervision admission + `fgos land` | `herdr-fgos-common/rust/src/fgos.rs:443` (dashboard merge-list box); `scripts/git/p-release-checks.sh:59` (comment) | delete as superseded |
| sync-root | `bin:3118-3144`, `sync-root.mjs` | Merge a root branch into its target. Native `fgos land` (branch onto target) | `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `core/task-specs/fgos-lock-fence.md`, `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md`; doctor rows `root-drift`, `delivered-not-on-trunk` print it | delete as superseded |
| promote-to-component | `bin:3145-3181`, `promote-to-component.mjs`, promote-engine/preflight | none | none | delete as unused |
| catchup | `bin:3189-3211`, `catchup.mjs`, `merge.mjs::performCatchUp` | Merge target into a blocked item's branch, re-verify, land. Native: `fgos land --catch-up` (main checkout), `fgos resync-worktree` (stale index); branch catch-up is the lead's rebase | `domains/coding/skills/fgos-coding-implement/SKILL.md`, `core/skills/_shared/catchup-self-recovery.md` | delete as superseded |
| main-checkout-reset | `bin:3383-3394`, `main-checkout-reset-guard.mjs` | No native door. Job is real (safety net for `git reset --hard` on the shared checkout) | `domains/coding/instructions/coding-worktree-safety.md:19`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md:327` | **port** -> native route (S3); shared with T2-T3 |
| hook decision-question (Node-served kind of `hook`) | `bin:3459-3497` `handleHook`, `hook.mjs`, `scripts/decision-question-hook.mjs` | `hook` already has native kinds `dispatch-decide, mailbox, mailbox-sync, questions, session-rotation`; this kind is still Node | `.claude/settings.json:126`, codex hooks, `apps/fgos/tests/mailbox_routes.rs:278`, `apps/fgos/src/routing.rs:1270` (test) | **port** (S4) if the owner answers Q1 "native"; the program end state (zero Node) leaves no "keep 76(b)" option past T7 |
| gate-approve | `bin:1947` | EXCLUDED: plan 261030 phase 07 removes it | | not mine |
| hook main-checkout-delete-guard | `scripts/main-checkout-delete-guard-hook.mjs` | T2-T3 (phase 1) | | not mine |

`fgos-runner` (`bin/fgos-runner.mjs`, package bin) is set B's (phase 8).

## 3. Door rows and doctor rows

| row | today | what the phases do |
|---|---|---|
| admit-store-access | retiredBy "S7: the Node adapter retires with the Node payload"; allowed `store_admission.rs`, `src/runner/worktree.mjs` | S6: drop `src/runner/worktree.mjs` from allowed; retiredBy -> "" (lasting door, Rust only) |
| agent-definition-tier-directories | retiredBy names S7; allowed `src/runner/agent-definitions.mjs`, `src/convention/domain-dirs.mjs`, `src/cli/command-registry.mjs`, `packages/execution/rust/src/agents.rs`, `apps/fgos/src/wiring/agents.rs` | S6: remove the three Node paths; `scripts/project-agents.mjs` reads `fgos agents --json`; retiredBy -> "" |
| footprint-write-scope-overlap-rule | allowed has Node consumers in `src/state`, `src/intake`, `src/workflow` (no `src/runner` path) | not touched by part B; part A/T6 remove their Node paths |
| resolve-invocation-root | debt `src/runner/worktree.mjs`, `src/native/host-bin-path.mjs`, `apps/fgos/src/wiring/mailbox_root.rs` | S6: debt `worktree.mjs` deleted with the file; retiredBy rewritten without "T7" step name |
| installation-shim-location | allowed includes `bin/fgos.mjs`, `src/native/host-bin-path.mjs` | final payload slice (program close / T9) removes them; nothing in part B |
| read-runner-capabilities-only-through-src-runner-capability-config-mjs | retiredBy ""; allowed only `src/runner/capability-config.mjs` | S6: the row names a deleted file: rename the job to "read runner.capabilities only through the execution config door" with allowed `packages/execution/rust/src/runner_config/**`, `seat_resolver/capability.rs`, or delete it if the `derive-executor-facts` row already holds the job |
| capability-rows-hold-jobs-and-tool-abilities | retiredBy "S7: the kept coding rows get a proper home"; allowed/debt empty | a config-content decision, not a file move: the T7 council says where kept coding capability rows live (domain registry vs runner config); then delete the row or rewrite retiredBy with no step name |
| kernel-lock-primitive | debt `packages/execution/node-addon/src/single_load.rs` | final payload slice (the addon goes with `legacy-node`); not part B |
| (also seen) execution-s-node-seam, node-callers-reach-execution-only-through-its-seam, the-node-bind-facade-has-only-its-named-callers | allowed list `loop.mjs`, `operation-choice.mjs`, `work-compat.mjs`, `work-dispatch.mjs`, `fanout-batch.mjs`, `bin/fgos-runner.mjs` | set B phase 8 (or whoever deletes them) removes those paths in the same change |

| doctor row (owner) | body | verdict |
|---|---|---|
| root-drift (bridge:S7) | `src/setup/registrations.mjs:716-879`, reads the frozen Work view + `fgw/<root>` drift; remedy text "run fgos sync-root" | delete with S2b (its remedy verb and its data go); handoff file `plans/261106-1216-doctor-readiness-only/phase-09-work-handoff.md:30` says the rows and the pointer go if Work is deleted |
| delivered-not-on-trunk (bridge:S7) | `registrations.mjs:883-947`, frozen view + `fgw/*` reachability | delete with S2b (same reason); a residual `fgw/*` branch list is a one-time report at S2b, not a doctor row |
| worker-slots-ceiling-usable (bridge:S7) | `registrations.mjs:1015-1031`, checks `workerSlots.ceiling` is a positive integer | not Work: port to Rust as a 20-line row owned by `rust:supervision` in `apps/fgos/src/wiring/doctor/supervision.rs`, reusing `required_capacity` (`apps/fgos/src/wiring/supervision.rs:605`) so the row and the reader agree (S5) |

## 4. Implementation slices

Ordering gates: **G1** decision 78 council answer "delete/shrink Work part B" (this report's recommendation). **G2** set B phase 8 on
main (or T7 takes it). **G3** council answer on plan 261030 (withdraw phase 06 or reshape it onto `fgos land`). **G4** owner Q1 (native
hooks). Every slice: rollback = revert its one commit; none changes an event-store format, config key or release manifest unless said.

| id | title | depends | footprint | Node deleted | Rust created/modified | routes retired | Node tests retired (new owner) | Rust tests | size (Node / Rust / tests) |
|---|---|---|---|---|---|---|---|---|---|
| B0 | (external) set B phases 4 and 8: runner engine | set B's own | set B's | loop, operation-choice, work-dispatch, fanout-batch, work-compat, prompt-templates, agent-roster, operation-capability, stray-writes, recovery, root-affinity, write-queue, worker-log, `bin/fgos-runner.mjs` (6,164 lines) | set B's | `fgos-runner` bin | ~13,400 lines under `test/runner/**` (set B's harvest names owners) | set B's | -6.2k / set B / -13.4k |
| S1 | Retire the frozen pull door (take, pick, return, unclaim) | G1, G2 | `bin/fgos.mjs` (arms + helpers + dead imports), `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-{routes,manifest}.json`, `src/runner/{claim-port,claim-liveness,frozen-judge,anti-loop}.mjs`, `apps/fgos-gateway/src/{mcp,gateway}.rs` (take/return bindings), `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`, `core/skills/{fgos-routing,fgos-lock-fence}/**`, `core/skills/_shared/coding-worker-contract.md`, `core/task-specs/{fgos-routing,fgos-lock-fence}.md`, `domains/coding/{skills,task-specs}/**` (only if set B left take/pick/return text), renders `.claude/skills/**`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `test/cli/**`, `test/runner/**`, `test/rust-host/**` vectors, `test/node-files-baseline.txt`, `packages/git/contracts/mutation-census.v1.json`, `changelog.d/<new>.md` | claim-port 266, claim-liveness 88, frozen-judge 101, anti-loop 256, bin ~560 | gateway: delete `take_work`/`return_work` and the two REST routes | take, pick, return, unclaim | cli/fgos-claim(679), fgos-claim-2(227), take-pick-claim-eligibility(195), fgos-return(1154), fgos-return-quoted-paths(38), runner/claim-port(599), claim-lock-window(123), concurrent-claim-eventlog-loss(95), claim-liveness(167), frozen-judge(104), anti-loop(367): behaviour removed (claims are `apps/fgos/tests/backlog_door.rs` `two_machine_claims_end_with_one_holder`; verify is `land` gate tests) | `cargo test -p fgos-gateway` (route table without the four), `apps/fgos/tests/*` unchanged | -1.27k / -40 / -3.7k |
| S2a | Retire unused/superseded merge verbs (review, reject, catchup, promote-to-component) | S1 | `bin/fgos.mjs`, registry + routes/manifest, `src/verbs/merge/{review,reject,catchup,promote-to-component}.mjs`, `src/runner/{github-adapter,promote-engine,promote-preflight}.mjs`, `src/runner/merge.mjs` (drop `performCatchUp`, `reviewDiff`), gateway reject binding, `core/skills/_shared/catchup-self-recovery.md`, `domains/coding/skills/fgos-coding-implement/**`, renders, tests, census, changelog | review 114, reject 23, catchup 132, promote 158, github-adapter 217, promote-engine 91, promote-preflight 76, merge.mjs ~150, bin ~90 | gateway: delete `reject_work` + REST reject | review, reject, catchup, promote-to-component | verbs/merge/catchup(266), runner/github-adapter(301), git/github-adapter-contract, promote-engine(167), promote-preflight(133), cli/fgos-review-pr-precedence(44), the review/reject/promote cases of direct/fgos-merge and direct/merge-gate: behaviour removed | `cargo test -p fgos-gateway` | -1.05k / -20 / -1.4k |
| S2b | Retire approve, sync-root, merge list/next and Work's Land | S2a, G3 | `bin/fgos.mjs` (arms, helpers, shell `releaseLand` hook `:3561`), registry + routes/manifest (`landsWork` entries), `src/verbs/merge/**` (rest), `src/runner/{merge,goal-check,attestation-guard,iron-law-gate,repo-locks}.mjs` (repo-locks only if S3 landed), `src/observe/approve-fault-log.mjs` (+ `capped-jsonl-log.mjs` if part A already removed `provider-capacity.mjs`), `src/setup/registrations.mjs` (rows root-drift, delivered-not-on-trunk, `IRON_LAW_*` exports), `packages/distribution/contracts/doctor-registry.v1.json`, gateway approve binding, `packages/herdr-fgos-common/rust/src/fgos.rs` + `herdr-dashboard/src/{app,ui}.rs` (merge-list box), `scripts/git/e3-bench.mjs` (land section), `core/skills/fgos-fanout/**`, `core/task-specs/fgos-fanout.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `domains/coding/skills/fgos-coding-planning/references/**`, renders, tests, census, changelog | approve 880, sync-root 289, merge(verb) 191, iron-law-level 58, merge.mjs ~1,060, goal-check 205, attestation-guard 83, iron-law-gate 71, approve-fault-log, bin ~150, registrations ~230 | gateway `approve_work` + REST; herdr merge-list box and `fetch_merge_list`; doctor registry rows | approve, sync-root, merge | verbs/merge/approve(454)+leaf(202)+fixtures(145), direct/fgos-merge(955), direct/merge-gate(638), cli/fgos-approve, fgos-merge*, post-merge 1-4, iron-law-gate(296), runner/merge(1685), merge-land, merge-quoted-paths, merge-target-slot-multiprocess, land-vs-manual-commit, goal-check(287), attestation-guard(194), e2e/self-improve-loop(323), setup doctor-row cases: behaviour moved to `fgos land` (`cargo test -p fgos-supervision --test land`, `packages/git/rust` land tests) or removed (per-item Iron Law, per-item approve) | `cargo test -p herdr-fgos-common -p herdr-dashboard -p fgos-gateway`; `cargo test -p fgos --test doctor*` row list | -3.4k / -150 / -6.5k |
| S3 | Native `main-checkout-reset` | G1 (parallel with S1) | `apps/fgos/src/wiring/main_checkout_reset.rs` (new), `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/routing.rs`, routes/manifest, `src/cli/command-registry.mjs`, `bin/fgos.mjs` (arm `:3383`), `src/runner/main-checkout-reset-guard.mjs`, `apps/fgos/tests/main_checkout_reset.rs` (new), `test/runner/main-checkout-reset-guard.test.mjs`, census | main-checkout-reset-guard 158, bin 15 | new wiring ~150 over `fgos_git` restore (`restore.rs:719,730`) + holder-lock main-checkout + whole-repo status; refusals `lock-timeout`, dirty-tree-without-`--confirm`, not-main-checkout kept byte-equal | route main-checkout-reset -> native | runner/main-checkout-reset-guard(105) -> `apps/fgos/tests/main_checkout_reset.rs` (dirty refuse, confirm resets, held lock refuses, linked worktree refuses) | new ~180 | -0.17k / +150 / -0.1k (+0.18k Rust tests) |
| S4 | Native `hook decision-question` | G4 (parallel with S1, S3) | `packages/questions/contracts/decision-template.v1.json` (new: part keys, titles, hints, labels, discovery set, min 20 chars), `packages/questions/rust/src/template.rs` (new), `apps/fgos/src/wiring/decision_question_hook.rs` (new; payload normalizer standard/agy, answer exit 2 / JSON), `apps/fgos/src/routing.rs`, routes (`hook` `native_subcommands` += `decision-question`), `bin/fgos.mjs` (`handleHook` in-process branch), `src/runner/hook.mjs`, `scripts/decision-question-hook.mjs`, `test/scripts/decision-question-hook.test.mjs`, census | hook.mjs 86, script 5, bin ~10; `decision-question.mjs` only if part A already deleted its `ask`/intake callers, else its labels are read from the new contract (no twin rule text) | template check ~120, hook ~130 | `hook decision-question` -> native | scripts/decision-question-hook(105) -> `apps/fgos/tests/decision_question_hook.rs` (both formats, transcript turn text, allow on unparsable payload, discovery parts) + unit tests in `fgos-questions` | ~170 | -0.1k / +250 / +0.07k net |
| S5 | `worker-slots-ceiling-usable` to Rust | none (parallel) | `apps/fgos/src/wiring/doctor/supervision.rs`, `packages/distribution/contracts/doctor-registry.v1.json` (owner `rust:supervision`), `src/setup/registrations.mjs` (row body), `test/setup/checks-doctor-config.test.mjs` (case) | ~17 | ~25 reusing `required_capacity` | none | the `checks-doctor-config` case -> Rust row test | ~30 | -0.02k / +25 / +0.03k |
| S6 | Shared runner adapters (final, with program close) | part A, T6, T9 doctor-bridge removal, S1-S2b | `src/runner/{paths,worktree,agent-definitions,capability-config,rigor,repo-locks}.mjs`, `scripts/{project-agents.mjs,fgos-session-start-hook.mjs,lib/git-ports.mjs}`, `domains/coding/harness/enrich-and-validate-contract.mjs`, door rows in `packages/component-authority/model/doors/*.yaml` (section 3) | paths 274, worktree 558, agent-definitions 268, capability-config 154, rigor 22 (+ repo-locks 53 if left) | none (Rust doors exist); scripts call `fgos agents --json`, `fgos worktree`, `git rev-parse` | none | runner/paths, worktree(1033), worktree-*, agent-definitions, capability-config, runner-schema-vocabulary, invocation-root-table: owners are `packages/git/rust` invocation_root/store_admission/worktree tests, `packages/execution/rust` agents tests | none | -1.3k / 0 / -2.5k |

Proof commands per slice (all from the worktree):
- S1: `run-one test/rust-host/command-routes.test.mjs`, `test/cli/fgos-manifest.test.mjs`, `test/cli/unknown-flag-rejection.test.mjs`, `test/architecture.test.mjs`; `cargo test -p fgos-gateway`; `node scripts/export-command-selectors.mjs --check`; `npm run build:skills` then `git diff --exit-code` on renders; `node scripts/git-one-door-scan.mjs --root . --write-census`; then `npm test` + `cargo test --workspace` via `fgos release check --worktree <path>`.
- S2a/S2b: as S1 plus `cargo test -p herdr-fgos-common -p herdr-dashboard`, `cargo test -p fgos-supervision --test land`, `cargo test -p fgos` doctor-registry tests, `run-one test/setup/<doctor registry test>`; `rg -n "fgos (approve|sync-root|merge|review|reject|catchup|promote-to-component)\b" core domains .claude docs/how-to .githooks scripts` prints nothing.
- S3: `cargo test -p fgos --test main_checkout_reset`; `test/rust-host/command-routes.test.mjs`.
- S4: `cargo test -p fgos-questions`, `cargo test -p fgos --test decision_question_hook --test mailbox_routes`; `test/rust-host/command-routes.test.mjs`.
- S5: `cargo test -p fgos` doctor supervision tests; `run-one test/setup/checks-doctor-config.test.mjs`.
- S6: `test/architecture.test.mjs`, `git ls-files 'src/runner/*.mjs'` prints only part A files (none after part A), `fgos authority check`.

Parallel sets: {S1, S3, S4, S5} have disjoint footprints except `bin/fgos.mjs`, `command-registry.mjs`, routes/manifest and the census, which are hot files: one writer at a time (land S3/S4/S5 first, they are small), S1 -> S2a -> S2b serial.

## 5. Hard spots and questions

1. **Product choice for the council (decision 78 frame "gate" and "artifact approve").** Deleting `approve`/`reject` removes the only
   per-item human merge approval (dashboard REST `/v1/work/{id}/approve|reject`, MCP `approve_work`) and the merge-time Iron Law
   (`ironLaw.level`, `--acknowledge-iron-law`). `fgos land` has neither. Options: (a) drop both (land gates are the bar; recommended,
   consistent with "a ready plan runs to done without the owner"); (b) keep a human merge consent and/or Iron Law as a land gate built by
   plan 261030 reshaped onto `fgos land` (its phase 06 currently targets `approve.mjs`/`sync-root.mjs`, which this report deletes).
2. **Excluded plan 261030 (gate door).** Branch `plan/gate-door-two-levels` has no commits beyond main (checked `git log
   origin/main..plan/gate-door-two-levels`). Its phases claim: 04 -> `iron-law-gate.mjs`, `iron-law-level.mjs`, `approve.mjs:376`,
   `sync-root.mjs:89`; 06 -> `src/verbs/merge/`, `iron-law-gate.mjs`, `core/skills/fgos-fanout`; 07 -> `gate-approve`. **Must wait for
   it (G3): S2b only.** Left to part B without waiting: S1, S2a (review, reject, catchup, promote-to-component, github-adapter,
   promote-engine/preflight), S3, S4, S5, S6, and every runner file except `iron-law-gate.mjs`. If the council withdraws phase 06,
   S2b deletes those files; if it reshapes onto land, S2b still deletes them and 261030 adds its check to the land door.
3. **Set B couples everything.** `loop.mjs` imports `claim-port`, `merge.mjs` (-> `approve.mjs`), `attestation-guard`, `goal-check`,
   `anti-loop`, `worktree`, `paths`; so S1/S2* wait for set B phase 8 (parked on set A's read port, which is now done). If set B stays
   draft, T7 should take phase 8 over rather than port anything. The fanout skill is a three-plan collision point (set B phase 4, 261030
   phase 06, S2b).
4. **Rust callers outside the runner** must move in the same slice (L10): `apps/fgos-gateway` (`mcp.rs:337-358`, `gateway.rs:1053-1083`,
   "row 54", owned by the gateway owner of ds-64l3h22msc) and `packages/herdr-fgos-common` + `herdr-dashboard` (merge-list box; the
   dashboard also reads `list --all`, `triage` from the frozen store, part A's concern). The gateway API contract
   `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml` changes with them.
5. **Cross-layer importers that hold shared adapters alive** (S6 cannot start before them): `paths.mjs` (observe, setup, state,
   intake, convention, verbs/state, session-start hook script, coding harness), `worktree.mjs` (`workflow/unit-handoff.mjs` T6,
   `verbs/state/move.mjs` part A, `setup/registrations.mjs` doctor bridge, `scripts/lib/git-ports.mjs`), `agent-definitions.mjs`
   (`session-host/head-start.mjs`, `workflow/case-start.mjs`, doctor), `capability-config.mjs` (T6 propose, S6b doctor, part A
   `legacy-seat-read.mjs`, plan-lint arm), `merge.mjs::cleanupMergedBranch` and `clearBeaconIfOwn` (part A's `cleanup` verb,
   `bin:1198,1210`), `work-dispatch.mjs` (`src/setup/doctor-bridge.mjs:170`). `main-checkout-activity.mjs` stays with T2-T3
   (`.githooks/pre-commit:32`).
6. **State that outlives the code.** (a) Retained Land candidates journalled by an old Work land are released today only by
   `releaseRecordedLand` (`merge.mjs:1162`, from the shell after every `landsWork` verb), keyed on Work events. Before S2b: check
   `fgos git status` shows none on this repo, and decide whether `fgos git recover` must acknowledge such leftovers in other projects
   (otherwise they stay as incidents). (b) `fgw/<id>` branches and `.claude/worktrees/` checkouts made by `pick` remain; doctor rows that
   reported them go in S2b, so emit a one-time list. (c) Frozen-store events (`work.*`, runtime claim files under `.fgos/`) keep their
   format; no Rust port reads them, so no byte compatibility is needed beyond part A's fold, which keeps reading them until the store is
   deleted.
7. **Mission #1 (other projects).** fgOS is installed globally; other projects may still drive tsk items through `fgos-routing`
   (`fgos take`/`return`, `core/skills/fgos-routing/SKILL.md:90-107`) and the coding skills. Set A's frozen import was this repo only
   (`reports/frozen-work-triage.md`); `fgos migrate portfolio` moves the backlog table, not frozen items. Question: does the release that
   deletes these verbs need a `migrate` step (frozen open items -> `fgos backlog` rows as `parked`), or a changelog note only?
8. **`decision-question` overlap.** The Node checker also validates `fgos ask` and intake text (`status-fsm.mjs`, `intake/*`), part A
   verbs that `fgos questions ask` (Rust, structured parts) supersedes. If part A deletes them first, S4 deletes the Node file outright;
   otherwise the label table moves to the new contract JSON and both read it until part A lands (one source, no rule twin).
9. **`worker-slots-ceiling-usable`**: the schema says `minimum: 1` (`core/config-schema/workerSlots.schema.yaml`) but no Rust doctor row
   validates effective config against schemas, and the readers refuse only at use (`config-invalid:workerSlots.ceiling`). Port (S5)
   unless a generic config-schema row is planned elsewhere.
10. **Dead code found on the way** (free in S1): three dead imports in `bin/fgos.mjs` (`appendWorkerLog`, `visitCount`, `detectTrunk`);
    `operation-capability.mjs` and `stray-writes.mjs` have no test.
