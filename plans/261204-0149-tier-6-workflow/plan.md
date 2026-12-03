---
contract: plan-v1
title: "Tier 6 closes: propose takes its domain from the guide, the tested digest travels from verify to the receipt, the case-close prune test has its proof, and the workflow model row says what the code is"
description: "Step 7, tier 6, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of T6-workflow (component workflow, src/workflow/) that no other plan owns and that need no owner pick or live-only proof, re-checked on main 2026-12-04 at a058f66e78. Phases 1 and 3 share no file with running tier 5; phases 2 and 4 hold on named tier-5 landings."
status: running
priority: P2
blockedBy: []
base: 3354930f80039028388cb679dac97daeecb4dffe
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-6.md
  - plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md
  - plans/standing-orders.md
  - p-5w4uk2axh5
  - p-xtwobjzl2i
  - p-tgzw6xmsru
created: 2026-12-04
footprint:
  - plans/261204-0149-tier-6-workflow/**
  - src/workflow/propose-classify.mjs
  - src/workflow/propose.mjs
  - test/workflow/propose-classify.test.mjs
  - test/workflow/propose.test.mjs
  - packages/execution/engine/src/unit_run/verify.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/rust/src/outcome/mod.rs
  - packages/execution/engine/tests/unit_run.rs
  - src/workflow/case-admission-port.mjs
  - src/workflow/case-projection.mjs
  - test/workflow/case-admission-port.test.mjs
  - src/workflow/case-close.mjs
  - test/workflow/case-close.test.mjs
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/layers.yaml
  - docs/platform/component-boundary.md
  - docs/platform/workflow/spec.md
  - plans/backlog/p-5w4uk2axh5-*.md
  - plans/backlog/p-xtwobjzl2i-*.md
  - plans/backlog/p-tgzw6xmsru-*.md
  - test/workflow/propose-validate.test.mjs
  - src/util/domain-dirs.mjs
  - test/util/domain-dirs.test.mjs
  - test/workflow/case-verbs.test.mjs
  - apps/fgos/src/wiring/execution_routes.rs
  - packages/execution/rust/src/loops/verify.rs
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - test/cli/fgos-case-doors.test.mjs
  - test/workflow/conductor-case.test.mjs
lead: head:lead-forgent-261204-0149-tier-6-1195b
host: fg-server2-jdp2bv
---

# Tier 6 closes: propose is domain-free, the tested digest is the one tested, the prune test is proven

This is step 7, tier 6, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-04,
with tier 4 done and tier 5 (`261204-0028`) running. Tier 6 is the stack value `T6-workflow`, whose one component is
`workflow` (`src/workflow/`). `work-driver` is no longer a component (an alias of `runner`, T8), so the scan's
work-driver defects D2 and D3 belong to tier 8, except D3's stale text, which this plan fixes because it is one doc
line.

**Scope.** Every open backlog row whose fix site sits in workflow, crossed with `scan-tier-6.md` and the closing
reports of tiers 2-5, re-checked on main at `a058f66e78` (2026-12-04). Earlier tiers handed one row to tier 6:
p-xtwobjzl2i (tier 5's left-out table: "both halves meet in tier 6"). Tiers 2-4 reopened none for workflow. Option A
of the standing order assigns no row to tier 6. p-5w4uk2axh5 (filed 2026-12-02 by the layerings measure) carries the
scan's domain-leak defect D1. Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-qkup63kpxm, p-88b4ae1e | already `done` (`4c10e3ec22`) or dropped |
| p-f367pplkhu | claimed by plan `261125-1125` phase 13 (phase `ready`, plan `draft`; its blocker is done) |
| p-tqbcrown4m, p-shtdt7wpfh, p-3u7ntmlhyz, p-djznnfrbbe, p-lwdpukgwhd | the Part B rows of spec `261023-1619`: each needs a decision first (which owner door writes consent; a new guard primitive and amended rules; who validates locators; whether shipped playbooks rely on receiptless `step.complete`; what assessor provenance means). Owner picks, listed in the closing report |
| p-zhjqb4sxfk, p-xz3rns7o52 | owner decisions (`q-pvl344blv5`; the discussion `ds-3in4yb5thk` is paused) |
| p-tslryr3buq | the owner chose "no retention rule now" (261108-0934 phase 20, 2026-11-18); its fix site is not workflow |
| wf-nested-frame-refund | the owner deferred it until a real nested case runs out of frame |
| wf-reopen-watch-measurements | needs counts from real runs, then the owner's Shape C / F16 decision |
| wf-coding-cutover | waits on p-uz3hc7gz37 (coding-domain, T7) and plan validation on real coding cases; spans T7 and T9 |
| p-7y75kf54rh | deleting the legacy ledger reader needs a scan of every machine's case ledgers first (live data on other machines) |
| p-24dxhwq7zr | no workflow fix site; seat trust, early exits and resume sit in T4/T5/session-host and need real council runs |
| plans `261101-2138` and `261020-2014` (done on main, stale status), spec `261023-1619` (Part A landed, Part B lives in its rows), `261024-2008` (landed; per-phase check), branches `delete-dead-node-execution-closure/p07`, `s6/p21-del2-wip` | step-0 cleanup, the supervisor's (`cleanup-list.md`), with the evidence in the scan and this plan |
| plan `261030-1029` (ready, new `fgos-gate` crate, nothing landed) | a new crate with no model row: a new component is beyond the rule for a stabilization tier; the supervisor should hold its admission until the owner confirms it |

## Outcome

1. **Propose takes its domain from the guide.** `propose-classify.mjs` reads slice kinds and `propose.mjs` reads the
   activity names (`implement-item`, `validate-plan`, `judge-ambiguity`) through the domain door
   (`src/util/domain-dirs.mjs`) for the case's domain, never from `domains/coding/` by path (p-5w4uk2axh5 code part,
   scan D1).
2. **The tested digest travels from verify to the receipt.** The verify checkpoint's durable result carries the
   digest of the tree it tested; the workflow adapter copies it onto the receipt without recomputing; a tree edited
   between verify and settle leaves the milestone stale, not achieved (p-xtwobjzl2i).
3. **The case-close prune test has its proof.** "concurrent prunes remove each directory once" passes 20 runs in a
   row alone, and its result in every full-suite run this plan makes is recorded (p-tgzw6xmsru).
4. **The workflow model row says what the code is.** `src/workflow/admission-peer.mjs` loses its held exception (it
   is an adapter, the component's default `infra`); `docs/platform/workflow/` is in workflow's paths; `T6-workflow`'s
   meaning names its component; `component-boundary.md` stops calling the live `src/runner/operation-choice.mjs`
   deleted (p-5w4uk2axh5 model part, scan D3 text).

## Acceptance criteria

1. [core] `rg -n 'domains/coding' src/workflow` and `rg -n "'implement-item'|'validate-plan'|'judge-ambiguity'"
   src/workflow/propose.mjs` find nothing; a test runs propose for a non-coding domain fixture and for coding with
   today's result; `node --test test/workflow/` passes; `node --test test/architecture.test.mjs` reports
   `domain-scope` 0 in workflow paths.
2. [core] A `packages/execution/engine/tests/unit_run.rs` case shows the verify result carrying the tested tree's
   digest; a `test/workflow/case-admission-port.test.mjs` case edits the tree between verify and settle and shows the
   receipt keeps the tested digest and the milestone is stale; `cargo test -p fgos-execution-engine -p
   fgos-execution` and `node --test test/workflow/` pass.
3. [core] The phase report records 20 consecutive passes of the case run alone (`node --test --test-name-pattern
   "concurrent prunes" test/workflow/case-close.test.mjs`), with no assertion weakened.
4. [debt-ok] The case's result in a full suite, 20 times. Debt-ok: 20 full-suite runs hold the machine-wide test queue
   for hours and block every other plan's gate; this plan records the case's result in every full-suite run it makes
   (each phase gate and the release check) and names the remaining count as debt.
5. [core] `components.yaml` has no exception line for `admission-peer.mjs` and lists `docs/platform/workflow/` in
   workflow's paths; `layers.yaml` `T6-workflow` names workflow; `rg -n 'operation-choice' docs/platform/component-boundary.md`
   gives its live path; `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs` passes and reports
   no violation in workflow paths.
6. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report.
   `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
   worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. `test/node-files-baseline.txt` only shrinks.
- Changing the hexagon rule (report-only by `q-rvwbfgqkyh` A); phase 4 removes the finding, not the rule.
- Moving the driver files of `runner` (T8).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Domain read in propose | workflow | survivor: `domainCatalog`/`readCompiledDomain` in `src/util/domain-dirs.mjs`; retired: the `domains/coding/slice-kinds.yaml` path and the three activity literals |
| Tested digest on the verify result | execution-core | survivor: the verify answer in `unit_run/verify.rs` and `evaluations_of`; retired: `testedPathsDigest` recomputing at settle |
| Receipt digest copy | workflow | survivor: `case-admission-port.mjs` copies, never computes |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Propose takes its domain from the guide](phase-01-propose-domain-from-guide.md) | - | src/workflow/propose-classify.mjs, src/workflow/propose.mjs, test/workflow/propose-classify.test.mjs, test/workflow/propose.test.mjs, `test/workflow/propose-validate.test.mjs`, `src/util/domain-dirs.mjs`, `test/util/domain-dirs.test.mjs` | 1 | done |
| 2 | [The tested digest travels from verify to the receipt](phase-02-tested-digest-to-receipt.md) | - | packages/execution/engine/src/unit_run/verify.rs, packages/execution/engine/src/unit_run/run.rs, packages/execution/rust/src/outcome/mod.rs, packages/execution/engine/tests/unit_run.rs, src/workflow/case-admission-port.mjs, src/workflow/case-projection.mjs, test/workflow/case-admission-port.test.mjs, `test/workflow/case-verbs.test.mjs`, `apps/fgos/src/wiring/execution_routes.rs`, `packages/execution/rust/src/loops/verify.rs` | 1 | done |
| 3 | [The case-close prune test has its proof](phase-03-prune-test-proof.md) | - | src/workflow/case-close.mjs, test/workflow/case-close.test.mjs | 1 | done |
| 4 | [The workflow model row says what the code is](phase-04-model-row-and-docs.md) | 1, 2, 3 | packages/component-authority/model/components.yaml, packages/component-authority/model/layers.yaml, docs/platform/component-boundary.md, docs/platform/workflow/spec.md | 2 | done |
| 5 | [Integrate, gate, close the rows](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261204-0149-tier-6-workflow/reports/**, plans/backlog/p-5w4uk2axh5-*.md, plans/backlog/p-xtwobjzl2i-*.md, plans/backlog/p-tgzw6xmsru-*.md, `docs/platform/README.md`, `docs/platform/architecture-map.md`, `docs/platform/component-boundary.md`, `test/cli/fgos-case-doors.test.mjs`, `test/workflow/conductor-case.test.mjs`, `src/workflow/case-admission-port.mjs`, `src/workflow/case-projection.mjs`, `test/workflow/case-admission-port.test.mjs` | 3 | running |

Phases 1-3 share no file and may run at once. Phase 4 follows them (it removes the exception once the code no longer
needs it and describes the final code). Waves state only what may run together; the lead starts no more phases at
once than the machine's capacity allows (one release gate per machine). Capabilities: phases 1-4 `code:implement`,
phase 5 `code:test`.

**Dependence on tier 5 (`261204-0028`).** Phases 1 and 3 do not depend on it: no tier-5 phase touches `src/workflow/`
or the workflow tests. So the supervisor may admit this plan into the second slot while tier 5 runs. Two phases hold,
each written as `draft` with a Hold line (not parked, p-qo6dsjzbfu); the lead lifts each with a land that sets its
row to `ready`:
- Phase 2 shares `packages/execution/engine/src/unit_run/run.rs` and `tests/unit_run.rs` with tier-5 phases 1 and 2.
  It lifts once tier-5 phase 2 has landed.
- Phase 4 shares `components.yaml` and `layers.yaml` with tier-5 phase 8. It lifts once tier-5 phase 8 has landed.

Phase 5 closes the tier only after both, so tier 6 is checked after tier 5's code lands (D4). Two draft plans,
`261125-1125` (phase 13) and `261125-2137` (phase 3), also write `src/workflow/propose.mjs`; neither is admitted, and
whichever runs after this plan starts from its result.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-0149-tier-6-workflow` and `fgos resource-check
--plan plans/261204-0149-tier-6-workflow`.

Prior art reused: the domain door `src/util/domain-dirs.mjs`; the verify answer of `unit_run/verify.rs`;
`digestSubject` (moved to where verify runs, not duplicated); the three prune race fixes (`d6c3b2c7d8`, `17a3cdb273`,
`f77a6fa712`). Missing and added: nothing beyond carrying one digest field.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, no new component, no `protectedConfigPaths` key. Removing
`admission-peer.mjs`'s held exception applies the owner's answer `q-rvwbfgqkyh` (A: fix it in code), it changes no
rule. Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. The two phases that share files with running tier 5 hold on a
named landing rather than blocking the plan. Each phase is internal code with no state outside the repository, so
the reverse path is a revert of its merge.

## Owner questions

None asked here. The closing report lists for the owner, with reason and benefit (RUL104): the Part B rows
(p-tqbcrown4m, p-shtdt7wpfh, p-3u7ntmlhyz, p-djznnfrbbe, p-lwdpukgwhd), p-zhjqb4sxfk, p-xz3rns7o52, and the
admission of plan `261030-1029` (new crate, no model row).

## Risks and rollback

- **A non-coding domain has no slice kinds.** Propose refuses by name when the case's domain declares none, instead of
  silently using coding's; the coding result is unchanged (criterion 1).
- **Old receipts lack the tested digest.** Old verify results without the field keep today's behaviour (the digest is
  unknown, so the milestone is not achieved on freshness); only new results carry it.
- **The prune test fails again.** Phase 3 stops and proves the cause before any change, as the row requires.
- **Held phases.** If tier 5 stalls, phases 1 and 3 still land; held phases wait and the closing report names the
  wait. Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
