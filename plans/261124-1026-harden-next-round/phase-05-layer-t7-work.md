# Phase 5: Layer T7 Work, last (program step S7)

Capability: `code:review` for steps 1–3; the implementation runs in the sub-plan.

This phase is program step S7 of `plans/261114-2051-rust-verb-migration-program` (D18), run as the HARDEN loop. It
carries S7's exit items from that program row (zero `legacy-cli` routes, migration doc §12 removal gates, F0 twin rows
retired, bridged doctor rows into Rust, `init`'s Work-store step into Rust, `src/setup/doctor-bridge.mjs` and its host
caller deleted, and "restore the parity runner from history for the bridged doctor rows and keep the S4 doctor
fixtures") unless the decision 78 council deletes or shrinks Work instead.

## Gate

All must hold:

- Phase 4 is closed (`reports/phase-04-close.md`), after the packaging release (option B of 2026-11-18).
- Discussion `plans/discussions/ds-ubqlutna6r-domain-agnostic-item-component/DISCUSSION.md` is settled and its plan
  has landed (D19). That plan is `plans/261125-2137-domain-agnostic-item-component`, done at 2026-12-14
  (phase 16 landed in `6be5c6f9e6`), so this condition holds: add it to this phase's sub-plan `blockedBy`.

## Inputs

- Phase 0 report: rows for `work-item`, `runner` (tier 7), the domain components and the Work arms of `host-surface`;
  triage (always full, decision 78); job → doors map; door rows assigned to T7 (D21).
- Discussion §6 inventory rows 11, 12, 17, 18 and 19 (Work arms); §3 O1, H4 (WORK ledger rows); the doctor debt 2f
  handed over by doors (D6).
- Decision 78: `plans/261021-1118-harden-low-layers-bottom-up/lessons.md` (lines near 13, 104, 152).
- Program row S7: `plans/261114-2051-rust-verb-migration-program/plan.md`.
- Handed over by program `261114-2051` (backlog `p-kmjpeyui2e`), each moved or deleted by the sub-plan:
  - S1's decision-question hook, `src/state/decision-question.mjs` and `src/runner/hook.mjs` (N3), done the way the
    owner answers Q1 in phase 1's batch (native Rust hook, or kept per decision 76(b) until the payload goes).
  - The two readers of `src/observe/capped-jsonl-log.mjs`, `src/runner/dispatch/provider-capacity.mjs` and
    `src/observe/approve-fault-log.mjs` (the program assigned them to S6a and S7; S6a closed without them), and the
    module itself with its last reader.
- Hand-off from `plans/261106-1216-doctor-readiness-only/phase-09-work-handoff.md` (owner option A, 2026-12-12): the
  five `bridge:S7` Work doctor rows `work-classification-vocabulary`, `work-step-vocabulary`,
  `work-recorded-conflicts`, `root-drift` and `delivered-not-on-trunk` (judgments listed in that file). When this layer
  ports or removes them, each judgment is answered by a Work read verb (an existing one first, RUL104), and doctor
  keeps one `work-incidents` pointer row (`pointer: true`, warns, ≤ 250 ms, names the verb). If the decision 78
  council deletes Work, the rows and the pointer go with it.
- The draft `plans/261030-1029-harden-gate-door-two-levels` (owner decision 55: one Rust gate door decides, Work only
  shows; back to draft 2026-12-05). The gate is one of the human touch points the decision 78 council settles, so the
  council reads that design as its gate input and its answer says whether the draft is built, reshaped or withdrawn.
  Some of its facts are stale at 2026-12-14 (`gate-bypass` is already a native route; `src/setup/agent-hooks.mjs` and
  `docs/specs/workflow.md` are gone).

## Files it may write

`plans/261124-1026-harden-next-round/reports/phase-05*`. Code, specs and the model change only through the sub-plan.

## Steps

1. Open the decision 78 council. Its first question is keep, shrink or delete Work (D18), under the owner's frame: a
   flexible storage core plus the human touch points of lifecycle, gate and question, and artifact. The answer goes
   into the batched owner ask.
2. Then run the per-layer loop as phase 1 lists it (steps 1–9), on the shape the owner settled.
3. The sub-plan removes the last `legacy-cli` route, the `legacy-node` payload (`bin/fgos.mjs` and `src/**/*.mjs`)
   and the `native` door, with every caller in the same change (L10).

## Verify

`reports/phase-05-close.md` holds the phase 1 close evidence, plus: every door row assigned to T7 closed (`kernel-lock-primitive`, `read-and-clear-a-hot-mutex-record`, and the
S6b/S7 rows phase 0 assigns here; proof: `grep -l '^retiredBy: "261124-1026-harden-next-round#T7' packages/component-authority/model/doors/*.yaml`
prints nothing),
`grep -c '"legacy-cli"' packages/host-runtime/contracts/command-routes.json` is 0, and
`git ls-files 'src/*.mjs' 'bin/*.mjs'` prints nothing. As the last layer, the sub-plan also retires the step-name
glossary the program left (`261114-2051` "Named debt and hand-offs"): no `bridge:S6b|S7` doctor label remains, and
the S6b/S7 patterns in `test/architecture.test.mjs` are gone with the rows they checked.

## Rollback

Code reverts through the sub-plan; delete this phase's reports.
