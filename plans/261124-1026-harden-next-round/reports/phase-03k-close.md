# Phase 3k: Execution seam shrink and T6 layer close

Measured on branch `plan/harden-next-round` on 2026-12-15, against the branch point `b7c0fa4f77` (v0.2.0-rc.29).
T6 commits: `9026dd3712` (3a, D-ADR0092 and the crate skeleton) through `ecae3285f9` (3j) and the 3k commit.

## 1. The seam shrink (this phase)

The exports of `src/native/execution-door.mjs` were recomputed with the §0 script of
`reports/phase-00-inventory-t6.md` (every named import from the seam across `src`, `bin`, `test`, `scripts`,
`core`, `packages`).

| Measure | Before 3k (`ecae3285f9`) | After 3k |
|---|---|---|
| `src/native/execution-door.mjs` | 703 lines, 87 export statements | 590 lines, 36 export statements |
| `packages/execution/node-addon/src/execution.rs` | 1,171 lines, 66 napi functions | 439 lines, 21 napi functions |
| `test/native/execution-door.test.mjs` | 142 lines | 124 lines |

Deleted with their addon functions (no caller anywhere): `isCaseId`, `runsRoot`, `gateAnswerFile`, `custodyHeld`,
`worktreeKey`, `worktreeAdminScopeName`, `unitRunFacts`, `removeUnitRun`, `releasedUnitRunSettle`,
`snapshotRunnerConfig`, `resolveCollaboration`, `checkCatalog`, `deepEqual`, `normalizeStanceOptions`,
`foldRunSetting`, `existingPlanRef`, `planFromFlags`, `detectHerdrPresent`, `userRuntimeDir`,
`resolveRuntimeSocketDir`, `requestCancel`, `currentDispatchDepth`, `isVerdict`, `infrastructure`, `evaluationsOf`,
`legacyFamilyOf`, `assertNoSeatTier`, `assertNoUnitTier`, `verifyCommandOf`, `verifySeatResult`,
`detectRetiredPatternKeys`, `formatRetiredKeySentence`, `runTimeoutProblem` (with the Node-only
`assertRunTimeoutMs`), `assertReasoningEffort`, `providerAccountInventory`, `legacyStateKey`, `headOf`,
`anonymousInputName`, `reportDigest`. Clippy then named the helpers only they used (`collaboration_json`,
`collaboration_refused`, `Owner`, `owner_of`, `plan_checks`, `env_lookup`, `outcome_text`, `seat_refused`,
`AccountsMachine`) and six imports; all deleted.

Deleted test-only exports (only `test/native/execution-door.test.mjs` asked them) and their assertions, with the
proof that owns each behaviour now (design principle 8):

| Export (addon fn) | Owning proof |
|---|---|
| `judgeUnitRun` | `packages/execution/rust/src/record_facts.rs` tests; `packages/workflow/rust/src/close.rs` (the prune caller) |
| `seatKeyOf` | `packages/execution/rust/tests/core_loops.rs` |
| `checkDeclaredSeats` | `packages/execution/rust/tests/core_loops.rs`, `core_unit.rs` |
| `seatSessionDir` | `packages/execution/rust/src/seat_session.rs` tests; `packages/execution/engine/tests/confinement_request.rs` |
| `validateRunnerLoopsShape`, `attributeRunnerConfigError` (`attributedRefusal`) | `apps/fgos/src/wiring/doctor/execution.rs` (`a_catalog_problem_is_attributed_to_the_file_and_line_its_value_came_from`, the loops-bounds tests); `runner_check.rs` unit tests |

The brief named four test-only exports; the recount found six asserted only by the seam's own test, so all six
went. Kept although only tests ask them, because a kept test outside the seam uses them: `runDirOf`
(`test/helpers/workflow-case-fixture.mjs`), `loopOf` and `shippedCatalog` (`core-workflow-seats`),
`executionVocabulary` (`seat-binding/client`), `handoffRef` (`convention/seat-id`), `parseAccountPin`
(`account-pin`), `validateUnit` (`runner/work-unit-for`). Un-exported (still used inside the seam):
`commonDottedParent`, `HOST_VERSION_MISMATCH`, `EXECUTION_PREFIX`, `EXECUTION_PROTOCOL`, `executionOpSync`, the
`withLegacyView` re-export.

Out of scope, left as they are: the host-route wrappers `prepareConfinementInHost`, `launchSessionInHost`,
`bindHeadSeatInHost`, `providerCapacityStatePathsInHost`, `quarantineAccountInHost` and `unservedToolAbilitiesOf`.
They have no Node caller either, but each fronts a host route (`fgos internal execution <op>`); retiring one means
retiring its route and contract rows, which belongs to the T7 seam close (5d–5p), not to this phase.

The addon's `execution` contract version stays 3: the payload and the addon ship in one release, and the payload
no longer asks any removed function.

Door rows: `list-run-directories.yaml` loses the seam's `runsRoot` row (its `retiredBy` now names the addon's
assignment-layout carrier, which goes with `src/runner/operation-choice.mjs` in T7); `execution-s-node-seam.yaml`
keeps its importer list (all T7 Work callers) and records that T6 is done.

## 2. T6 before and after (H1)

H1 ("Workflow in Node, no crate, rows on the bridge", `phase-00-recount.md` §5) is **closed**: the Workflow is the
crate `packages/workflow/rust` (D-ADR0092), every `workflow` verb is native (`command-routes.json` `workflow` is
`native`, owner `packages/workflow/rust`), no doctor row is owned by `bridge:S6b`, and case admission runs in the
host's process (no admission peer across processes).

| Measure | `b7c0fa4f77` | After 3k |
|---|---|---|
| `src/workflow/*.mjs` | 7,744 lines | 860 lines (kernel trio `definition`, `guide-schema`, `steps`: T7 debt, see below) |
| `src/runner/dispatch/*.mjs` | 4,972 lines | `run-timeout.mjs` only (T7 debt, imported by `definition.mjs`) |
| `src/native/execution-door.mjs` | 748 lines | 590 lines |
| `test/workflow/*.mjs` | 9,758 lines | 376 lines |
| `packages/workflow/rust/src` | none | 15,078 lines (sizes per component: `docs/platform/workflow/spec.md` §9) |
| Workflow host wiring and doctor | Node | `apps/fgos/src/wiring/{workflow,workflow_start,workflow_advance}.rs` 2,314; `doctor/workflow.rs` 1,104 |
| Rust tests | none | `packages/workflow/rust/tests` 6,112; `apps/fgos/tests/workflow_verbs.rs` 2,183 |
| doctor rows `bridge:S6b` | 7 (`phase-00-inventory-t6.md` §3) | 0 |

Net Δ (paths of T6: `src/workflow`, `src/runner/dispatch`, the seam; and the Rust crate, wiring, doctor, addon,
verb tests): Node −12,050 / +58; Rust +27,876 / −745 gross, tests included. The inventory expected Node −8.4k and
Rust +10.5k; Node went further (S1 deleted the dispatch twins whole) and Rust went higher. What pays for the
Rust: the definition kernel and admission rules carry named refusals and byte-compatible vectors recorded from
Node (`packages/workflow/contracts/definition/`, the ledger write vectors), the propose module (1,884 lines in
`propose/mod.rs`) folds what Node spread across four files plus the tool-presence probe, and the host tests
(`workflow_verbs.rs`) replace ~9.4k lines of Node tests with real-process proofs.

## 3. What stays (named debt, T7)

- `src/workflow/{definition,guide-schema,steps}.mjs` (860 lines) and `src/runner/dispatch/run-timeout.mjs`,
  `src/runner/execution/outcome.mjs`: the Node definition kernel the remaining Work callers read
  (`node-callers-reach-execution-only-through-its-seam...yaml` row `S6b: the Workflow twins`). They go in T7.
- The run-unit caller channel of the admission peer (`peer.rs`, the admission-peer contract cut to events): its
  callers are the T7 Work runner files (`work-dispatch`, `fanout-batch`, `operation-choice`); see the 3j deviation.
- The six host-route wrappers named in §1.
- The F-rows of the Workflow spec were not touched: the plan's step 2 names them, the brief of this run did not,
  and no F-row states something the move to Rust made false.

## 4. Owner ideas and live-proof items

Owner ideas (RUL104: recorded, not done):

- Retire the host routes behind the six unused host-route wrappers (`prepare-confinement`, `launch-session`,
  `bind-head-seat`, `provider-capacity-paths`, `quarantine-account`, `tool-abilities`) once the T7 seam close
  confirms no host-side caller needs the route form. Evidence: the §0 recount finds no Node caller of any of them.

Live-proof items (`[core][live-proof]`, provable only on an activated release): none new in 3k. The workflow verbs
running from the activated release (`fgos workflow status|start|resume` on a project that is not this checkout)
stay with the program close (5r).
