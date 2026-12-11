# Layering debt ledger B (sổ nợ phân tầng): what waits

Part B of two. Part A (`lead-261207-1231-component-authority-layering-debt-ledger-A.md`) holds what can be paid now; this file holds the rest, each with what it waits for.
Definitions, source, date and the attribution method are in part A. Here: 372 violations and 108 exception lines.

## 1. What each item waits for

Source for the Rust migration column: `plans/261114-2051-rust-verb-migration-program/plan.md` (steps F0-S7, owner-approved
order), read; nothing executed.

| Directory (Node) | Violations (files) | Waits for | Pay by |
|---|---|---|---|
| `src/runner` | 96 (25) | S7 (tier-7 rest of `src/runner`); no plan; S7 waits on S6b and the held Work council (decision 78) | port |
| `src/workflow` | 82 (19) | S6b (`workflow` verb); entry is met (S6a landed 2026-11-22) but no plan is written. This is the one block that can be unblocked by writing a plan | port |
| `src/state` | 72 (11) | S7, as `src/runner` | port |
| `src/verbs` | 37 (14) | S7 for `src/verbs/state`; `src/verbs/events` was S3 (landed), so what is left there is not accounted for | port, remainder unchecked |
| `src/intake` | 16 (2) | S7 | port |
| `src/report` | 9 (3) | S7 | port |
| `src/session-host` | 30 (5) | Owner decision: not in the program; row p-kkkgpg6dzc (proposed) asks to move head and rotation use cases to Rust | port or fix in place |
| `src/setup` | 30 (9) | Owner decision: S4 landed; S7 deletes only `src/setup/doctor-bridge.mjs`, the rest has no stated fate | unchecked |

Reading: about three quarters of the Node violations belong to S6b and S7, neither of which has a plan, and S7 waits on a
decision still held (it covers about 52 verb arms). The rule that makes porting pay the debt is the gate itself: a Rust
file that copies an old violating edge is a new edge and is refused, so each port plan ends with zero violations for its
component. Porting is one way to pay layering debt, not a separate job.

## 2. Waves

| Wave | Items (violations in part B) | Trigger | Pay by |
|---|---|---|---|
| B1. Workflow | workflow (82) | Write the S6b plan with "workflow component at zero violations" as a core criterion | S6b port |
| B2. Owner decisions | session-host Node (30), setup (30) | Owner chooses: port to Rust or fix in place | per decision |
| B3. Work core (S7) | runner, work-state, intake, report, verbs/state, and with them host-surface and packaging-distribution Node | The Work council (decision 78) is decided, then S7 gets a plan | S7 port ("zero `legacy-cli` routes") |
| B4. Reader | 19 files the check cannot read | A reader for TypeScript and shell (separate item) | new reader, then judge |

Until each trigger fires, the gate only stops these from growing. Do not refactor the Node in B1 and B3 in place: the
port deletes it.

## 3. Debt per component (part B)

| Violations | Component | Tier | order-downward | port-wiring | ring | Exception lines | Open rows with this `area` (any topic) |
|---|---|---|---|---|---|---|---|
| 88 | work-state | T8 | 42 | 46 | 0 | 22 | p-ed6pdv7kgn, p-28dd950c, p-xnycgqbmkn |
| 86 | runner | T8 | 6 | 76 | 4 | 30 | p-nnbfsrxcss, p-2jadgugfkp, p-fgi5l7xhzn … |
| 82 | workflow | T6 | 16 | 66 | 0 | 11 | p-tqbcrown4m, p-7y75kf54rh, p-24dxhwq7zr … |
| 37 | host-surface | T9 | 0 | 37 | 0 | 14 | p-eiwz6yypdg, p-09351985, p-73d99989 … |
| 30 | session-host | T3 | 1 | 29 | 0 | 12 | p-rruuyqwz3o, p-auypprszfz, p-i3wtdpfeyk … |
| 30 | packaging-distribution | T9 | 4 | 26 | 0 | 6 | p-yb3bs5bfdc, p-zqhl44dv3e, p-sh2geqn5zz … |
| 9 | learning-docs-registry | T9 | 4 | 5 | 0 | 6 | — |
| 6 | agent-confinement | T5 | 1 | 1 | 4 | 0 | p-oqs75qwyco, p-qdjkc4ltoe, p-vukyn5cg3p … |
| 4 | dispatch-transport | T5 | 2 | 2 | 0 | 3 | — |
| 0 | event-store | T3 | 0 | 0 | 0 | 0 | p-ychq22hffn, p-lkankv25yz, p-zsy3fmbcpd … |
| 0 | holder-lock | T1 | 0 | 0 | 0 | 0 | p-k4tf5aerpc |
| 0 | session-rotation | T2 | 0 | 0 | 0 | 0 | p-lkbkcthzmi, p-kkkgpg6dzc |
| 0 | git | T2 | 0 | 0 | 0 | 0 | p-jjusaqtge3, p-avjhx3gxas, p-owuhoifa2p … |

## 4. Exception lines in part B

| Component | Lines | By layering | Changes nothing |
|---|---|---|---|
| runner | 30 | {'orchestration-ring': 7, 'hexagon': 14, 'stack': 9} | — |
| work-state | 22 | {'hexagon': 21, 'orchestration-ring': 1} | — |
| host-surface | 14 | {'hexagon': 14} | — |
| session-host | 12 | {'hexagon': 4, 'orchestration-ring': 4, 'stack': 4} | — |
| workflow | 11 | {'hexagon': 8, 'orchestration-ring': 3} | — |
| packaging-distribution | 6 | {'hexagon': 6} | — |
| learning-docs-registry | 6 | {'hexagon': 4, 'orchestration-ring': 1, 'stack': 1} | — |
| execution-core | 4 | {'hexagon': 2, 'orchestration-ring': 2} | — |
| dispatch-transport | 3 | {'hexagon': 1, 'orchestration-ring': 2} | — |

## 5. Files the check cannot read

- `apps/fgos-gateway/web/src/App.test.tsx`
- `apps/fgos-gateway/web/src/App.tsx`
- `apps/fgos-gateway/web/src/api/client.test.ts`
- `apps/fgos-gateway/web/src/api/client.ts`
- `apps/fgos-gateway/web/src/api/errors.ts`
- `apps/fgos-gateway/web/src/api/poll.ts`
- `apps/fgos-gateway/web/src/api/types.ts`
- `apps/fgos-gateway/web/src/lib/network.ts`
- `apps/fgos-gateway/web/src/lib/status.ts`
- `apps/fgos-gateway/web/src/main.tsx`
- `apps/fgos-gateway/web/src/screens/NeedsAnswer.test.tsx`
- `apps/fgos-gateway/web/src/screens/NeedsAnswer.tsx`
- `apps/fgos-gateway/web/src/screens/TaskDetail.test.tsx`
- `apps/fgos-gateway/web/src/screens/TaskDetail.tsx`
- `apps/fgos-gateway/web/src/screens/Taskboard.test.tsx`
- `apps/fgos-gateway/web/src/screens/Taskboard.tsx`
- `apps/fgos-gateway/web/vite.config.ts`
- `apps/fgos-gateway/web/vitest.config.ts`
- `packages/distribution/rust/src/launcher.sh`

The 18 TypeScript files are the gateway web app; the shell script is the distribution launcher. No reader exists for
either extension, so no rule judges them.

## 6. Every old violation in part B, by file

Format as in part A section 6.

### holder-lock (0, T1)


### session-rotation (0, T2)


### git (0, T2)


### session-host (30, T3)

- `src/session-host/head-start.mjs` (use-case) — 13: pw→infra×13
- `src/session-host/head-request.mjs` (use-case) — 9: pw→infra×9
- `src/session-host/head-stop.mjs` (use-case) — 5: pw→infra×5
- `src/session-host/head-plan.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/session-host/head-list.mjs` (use-case) — 1: pw→infra×1

### event-store (0, T3)


### agent-confinement (6, T5)

- `src/runner/dispatch/confinement/resources.mjs` (infra) — 3: od→kernel×1, pw→kernel×1, od→dispatcher×1
- `src/runner/dispatch/confinement/drivers/bwrap.mjs` (none) — 2: od→dispatcher×2
- `src/runner/dispatch/confinement/cleanup.mjs` (none) — 1: od→dispatcher×1

### dispatch-transport (4, T5)

- `src/runner/dispatch/llm-accounts.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/runner/dispatch/provider-capacity.mjs` (infra) — 2: od→kernel×1, pw→kernel×1

### workflow (82, T6)

- `src/workflow/case-start.mjs` (use-case) — 16: pw→infra×16
- `src/workflow/case-verbs.mjs` (use-case) — 14: pw→infra×14
- `src/workflow/runner.mjs` (use-case) — 10: pw→infra×10
- `src/workflow/propose.mjs` (use-case) — 9: pw→infra×9
- `src/workflow/loader.mjs` (infra) — 4: od→domain×1, od→kernel×1, pw→domain×1, pw→kernel×1
- `src/workflow/propose-classify.mjs` (infra) — 4: od→kernel×2, pw→kernel×2
- `src/workflow/case-admission.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-bindings.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-close.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-gate.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-lock.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-projection.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/case-runtime.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/checked.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/propose-frame.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/propose-validate.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/seats.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/unit-handoff.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/workflow/definition.mjs` (kernel) — 1: pw→infra×1

### work-state (88, T8)

- `src/state/store.mjs` (infra) — 30: od→domain×8, pw→domain×8, od→kernel×7, pw→kernel×7
- `src/intake/plan.mjs` (infra) — 14: od→domain×4, pw→domain×4, od→kernel×3, pw→kernel×3
- `src/state/porting-store.mjs` (infra) — 8: od→kernel×3, pw→kernel×3, od→domain×1, pw→domain×1
- `src/state/work-event-store.mjs` (infra) — 8: od→kernel×3, pw→kernel×3, od→domain×1, pw→domain×1
- `src/state/cleanup-harness.mjs` (infra) — 6: od→domain×2, pw→domain×2, od→kernel×1, pw→kernel×1
- `src/state/consumer-event-gate.mjs` (infra) — 6: od→kernel×3, pw→kernel×3
- `src/state/gate-bypass.mjs` (infra) — 6: od→kernel×3, pw→kernel×3
- `src/intake/discovery.mjs` (use-case) — 2: pw→infra×2
- `src/state/drift-status.mjs` (infra) — 2: od→domain×1, pw→domain×1
- `src/state/hot-lock.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/state/runtime-coordination.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/state/cursor.mjs` (use-case) — 1: pw→infra×1
- `src/state/graph-adapter.mjs` (domain) — 1: pw→infra×1

### runner (86, T8)

- `src/runner/merge.mjs` (use-case) — 14: pw→infra×14
- `src/runner/loop.mjs` (use-case) — 12: pw→infra×12
- `src/runner/operation-choice.mjs` (use-case) — 10: pw→infra×6, od→launcher×4
- `src/runner/main-checkout-reset-guard.mjs` (use-case) — 7: pw→infra×7
- `src/runner/work-dispatch.mjs` (use-case) — 6: pw→infra×6
- `src/runner/worktree.mjs` (infra) — 6: od→kernel×3, pw→kernel×3
- `src/runner/claim-port.mjs` (use-case) — 5: pw→infra×5
- `src/runner/fanout-batch.mjs` (use-case) — 5: pw→infra×5
- `src/runner/agent-definitions.mjs` (use-case) — 2: pw→infra×2
- `src/runner/attestation-guard.mjs` (use-case) — 2: pw→infra×2
- `src/runner/claim-liveness.mjs` (use-case) — 2: pw→infra×2
- `src/runner/goal-check.mjs` (use-case) — 2: pw→infra×2
- `src/runner/main-checkout-activity.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/runner/paths.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/runner/promote-engine.mjs` (use-case) — 2: pw→infra×2
- `src/runner/promote-preflight.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/runner/repo-locks.mjs` (use-case) — 2: pw→infra×2
- `src/runner/iron-law-gate.mjs` (use-case) — 1: pw→infra×1
- `src/runner/stray-writes.mjs` (use-case) — 1: pw→infra×1
- `src/runner/work-compat.mjs` (use-case) — 1: pw→infra×1

### host-surface (37, T9)

- `src/verbs/merge/approve.mjs` (use-case) — 7: pw→infra×7
- `src/verbs/merge/catchup.mjs` (use-case) — 3: pw→infra×3
- `src/verbs/merge/merge.mjs` (use-case) — 3: pw→infra×3
- `src/verbs/merge/promote-to-component.mjs` (use-case) — 3: pw→infra×3
- `src/verbs/merge/review.mjs` (use-case) — 3: pw→infra×3
- `src/verbs/state/read.mjs` (use-case) — 3: pw→infra×3
- `src/verbs/events/context.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/events/rebuild.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/merge/iron-law-level.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/merge/sync-root.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/state/edit.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/state/move.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/state/step.mjs` (use-case) — 2: pw→infra×2
- `src/verbs/merge/reject.mjs` (use-case) — 1: pw→infra×1

### packaging-distribution (30, T9)

- `src/setup/registrations.mjs` (use-case) — 10: pw→infra×10
- `src/setup/doctor-bridge.mjs` (use-case) — 4: pw→infra×4
- `src/setup/skill-wrappers.mjs` (infra) — 4: od→kernel×2, pw→kernel×2
- `src/setup/seat-binding-checks.mjs` (use-case) — 3: pw→infra×3
- `src/setup/bin-discovery.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/setup/blind-steps-proven-pools.mjs` (use-case) — 2: pw→infra×2
- `src/setup/mailbox-limits.mjs` (infra) — 2: od→kernel×1, pw→kernel×1
- `src/setup/workflow-catalog-reader.mjs` (use-case) — 2: pw→infra×2
- `src/setup/checks.mjs` (use-case) — 1: pw→infra×1

### learning-docs-registry (9, T9)

- `src/report/knowledge-lints.mjs` (infra) — 6: od→domain×3, pw→domain×3
- `src/report/enduser-index-generate.mjs` (infra) — 2: od→domain×1, pw→domain×1
- `src/report/knowledge-projection.mjs` (domain) — 1: pw→infra×1
