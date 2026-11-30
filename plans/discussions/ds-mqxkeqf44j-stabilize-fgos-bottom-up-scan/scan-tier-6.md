# Tier-6 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3). Spot-checked by the shaper: D1 domain leak (propose-classify.mjs hard-codes domains/coding/slice-kinds.yaml).

I found 27 open or half-done items on tier 6 (workflow, work-driver). Six are already done on main and 17 are real work. Nothing was changed and no `fgos` verb was run; I ran no tests, so any "N runs green" claim is unverified.

**Scope.** workflow is `src/workflow/` (33 files). Its `source` field adds nothing beyond that. work-driver has `paths: []` and `source: []`. I left out every item already in `scan-tier-0..3.md` or `scan-ring.md`. That covers p-2a3mlt6ufk, p-bb89e653, p-d2dc4f2e, p-kyen4k2k7z, p-wgbzcazoak, p-24daj7rjgg, p-djrgdijd2c, p-i3wtdpfeyk, p-nl4upzcvyh, p-7voq66pfrn, plans 261125-1125, 261125-2137, 261127-1247 and 261114-2051, discussions ds-ipvis4jkpc and ds-rgiiiu46gz, and branches opc/scan-lows, work/es-ab-head, s6/p19c-run, s6/p20-3, s6/p20-3-rework and s6/p21-wip-s2.

**Lens shorthand.**
- **W** = `6/infra/router*/core` (workflow: case ledger and admission sit between the proposer and dispatch).
- **W-orch** = `6/infra/orchestrator*/core` (the playbook runner, `runner.mjs`).
- **D** = `6/use-case/orchestrator*/core` (work-driver).
- `*` means the ring is inferred, because the model has no ring field.

## Items

| id | kind | component | stack/hex/ring/domain | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-7y75kf54rh | row | workflow | W | 2026-11 (-S "legacy-ledger-read.mjs" → 11-12) | open | `src/workflow/legacy-ledger-read.mjs` still exists. `store.mjs:9` imports it and `store.mjs:265` `isRerunnable` falls back to `legacyInfrastructureOf` | needs a scan of every machine's ledgers first | – | real-work S |
| p-f367pplkhu | row | workflow (`propose.mjs`) | W | 2026-11 (date in the row title: 2026-11-21) | open | Nothing in `src/workflow/` calls `scripts/plan-contract-check.mjs` (grep empty). The plan is a `source` of plan 261125-1125 (`plan.md:63`, acceptance item 6 at `:122`). The row cites `docs/discussions/workflow-engine`, which now lives at `plans/discussions/ds-chw4flstve-workflow-engine` (settled) | – | foreign-plan takeover | merge-into 261125-1125 |
| p-qkup63kpxm | row | workflow (`unit-handoff.mjs`) | W | 2026-11 (created 11-18) | already-done-on-main | `4c10e3ec22` (11-29): `unit-handoff.mjs:341` calls `createCheckout`. The door file `doors/checkout-make-provision-remove.yaml` no longer has a unit-handoff allowance, and `repo-locks.mjs` has no `addWorktree*`. Proof: `test/architecture.test.mjs` (not run). Left over: `src/runner/worktree.mjs:346` `WORKTREE_ADMIN` survives, now only as a lock-rank constant | – | – | close-with-evidence |
| p-tgzw6xmsru | row | workflow (`case-close.mjs`) | W | 2026-11 (created 11-22) | half-done | Three race fixes landed: `d6c3b2c7d8`, `17a3cdb273`, `f77a6fa712` (11-27, `src/workflow/case-close.mjs`). Test: `case-close.test.mjs:285` "concurrent prunes remove each directory once…". The 20-runs-in-a-row proof is not recorded | – | flaky red in every lead's full gate | close-with-evidence once 20 runs are recorded |
| p-tqbcrown4m | row | workflow (`runner.mjs` re-park) + the consent writer | W-orch | 2026-10 (created 10-24) | open | `subjectRef` appears nowhere in `src/workflow`. No consent writer handles `milestones` or computes the digest. The re-park path is `runner.mjs:9,61` (`consent-stale`). Its dependency p-3ydqquajy2 is `done` | spans tier 7 (where the writer lives is unverified) | – | real-work M |
| p-tslryr3buq | row | workflow (named by the row; the owner of plain-run retention is unverified) | W | 2026-11 (created 11-04) | half-done | Case prune landed (plan 261108-0934 P12, `done`; `case-close.mjs:66` removes Unit runs named in a ledger). Plain `fgos run` `asgn_*`/`unit-*` directories have no retention code, and the <1 s `dispatch inspect` target is not measured | may belong to runner (7) or run-supervisor (4) | waits on the owner's numbers | real-work M |
| p-zhjqb4sxfk | row | workflow (spec decision only) | W | 2026-11 (date in the row title: 2026-11-21) | open | Listed as proposed in `ds-yb4uz2p6hz` `DISCUSSION.md:687`. No "team per task type" text in `docs/platform/workflow/spec.md` | – | owner decision | real-work S |
| wf-coding-cutover | row | workflow (+work-state 7, host-surface 9) | W | 2026-10 (-S "Coding cutover" → 10-20) | open | `docs/platform/workflow/spec.md:10` says "coding cutover … is not done". `domains/coding/workflows/feature.yaml:127-128` says nothing reads the guide part yet. `src/setup/registrations.mjs:850` `work-step-vocabulary` and `command-registry.mjs:3341` `workflow operations` are both still there | spans tiers 7 and 9; whether `src/workflow` must change is unverified | p-uz3hc7gz37 (in-flight consent), plan-validated on coding cases | real-work L |
| wf-nested-frame-refund | row | workflow (`case-frame.mjs`) | W | 2026-10 (owner date in the row: 10-20) | open (owner deferred it until a real case runs out) | `case-frame.mjs:1-6,82` refunds only when the child fails to open. The only callers are `case-start.mjs:325,382`. No refund on `case.closed` | – | – | real-work M (deferred) |
| wf-reopen-watch-measurements | row | workflow | W | 2026-10 (-S → 10-20) | open | The refusal codes exist: `case-admission-port.mjs` (`playbook-case-admits-via-proposer-only`, `nested-write-from-confined-worker`), `case-admission.mjs` (`consent-stale`, `seat-launch-ceiling-exceeded`). No counts in spec §14 (`spec.md:642+`) | – | owner's Shape C / F16 reopen decision | real-work S (measurement) |
| p-shtdt7wpfh | row | workflow (`guide-schema.mjs`, admission) | W | 2026-10 (created 10-24) | open | `GUARD_PRIMITIVES` (`guide-schema.mjs:20-27`) has no `reviewer-verdict`. `verdict-seat-required` and `verify-command-required` appear nowhere | – | waits on p-djznnfrbbe | real-work M |
| p-3u7ntmlhyz | row | workflow (`case-projection.mjs`, `ref-digests.mjs`) | W | 2026-10 (created 10-24) | open | `readCaseProjection` (`case-projection.mjs:313-318`) gets `currentDigests` only from `playbookSubjectDigests`, which reads completed steps only (`ref-digests.mjs:156-164`). No locator code. `current-digest-unknown` exists at `case-projection.mjs:169` | the owner of locator validation is unnamed | reads p-xtwobjzl2i | real-work M |
| p-djznnfrbbe | row | workflow (`case-projection.mjs` fold) | W | 2026-10 (created 10-24) | open (partial groundwork) | `settle` and `gate.answer` already enforce the verify-receipt guard (`case-projection.mjs:115-137`). `step.complete` (`:109-114`) still achieves a milestone with no receipt, and there is no per-snapshot versioning | – | p-shtdt7wpfh | real-work M |
| p-lwdpukgwhd | row | workflow (seats/admission; ownership unverified) | W | 2026-10 (created 10-24) | open | No assessor or authorship check in `src/workflow`. `seats.mjs:133-183` "provenance" means seat expansion, not who authored the subject | – | p-shtdt7wpfh's first user | real-work M |
| p-xz3rns7o52 | row | workflow / work-driver (by the discussion's L1 leaning) | W | 2026-11 (created 11-26) | duplicate | Its Done-when ("settled discussion handed to a planner") conflicts with ds-3in4yb5thk `DISCUSSION.md:48` ("it is NOT handed to a planner") | – | – | merge-into ds-3in4yb5thk |
| p-88b4ae1e | row | workflow (reservations, by vocabulary) | W | 2026-07 (-S → 07-28) | stale | The audit target, the `.bee/bin` tree (`handleReservationsRelease`, `releaseHolds`), is gone. Grep finds those names only in `plans/` and `docs/history` | – | – | drop |
| 261101-2138 | plan (draft) | workflow (`propose*`) | W | 2026-11 | already-done-on-main | `3130002d4c` and `8c915a8b2d` (11-03), `96b0d12d94` (11-05). `core/skills/fgos-cook/SKILL.md:7` calls propose. Tests: `test/workflow/propose{,-frame,-classify,-validate}.test.mjs` | status says draft but the work is done | – | close-with-evidence (set status to done) |
| 261020-2014 | plan (running) | work-driver (conductor loop skill) | D | 2026-10 | already-done-on-main | `c1a3b7b59d` (10-20) added `core/skills/fgos-cook/` (SKILL.md, `references/reading-ak-plans.md`, `case-and-doors.md`). `fgos-run` `SKILL.md:58` points to it. Unit 4 (`route-table-pending.md`) was removed after propose superseded it (p-odyt6s44em, done) | status says running but the work is done | – | close-with-evidence |
| 261030-1029 | plan (ready) | workflow consent (phase 02) + new crate `fgos-gate` | W | 2026-10 | open (not started) | `packages/gate` is absent. `src/intake/risk-keywords.mjs` is still there. All 8 phases are `pending` (`plan.md:39-46`) | the new crate has no model row or tier; lowest tier is unverified (Event Store consumer, tier 3?) | – | real-work L |
| 261023-1619 | plan (ready, spec) | workflow (Part B) | W | 2026-10 | half-done | Part A landed: `core/config-standard/runner.yaml:638` `patterns:`, `d0982b1e84`. Part B is still open as rows p-tqbcrown4m, p-shtdt7wpfh, p-3u7ntmlhyz, p-djznnfrbbe, p-lwdpukgwhd, p-xtwobjzl2i, p-uz3hc7gz37 | – | – | close the spec; the remaining work lives in those rows |
| 261024-2008 | plan (draft) | workflow (phase 02) + runner/config | W | 2026-10 | already-done-on-main (phases 03-12 not each verified) | Phase 02: `8b0e37ff9e` (10-25), `activityUnitOf` in `admission-peer.mjs:13`. `resolveCollaboration` is used in `case-start.mjs` and `propose-frame.mjs`. `--params` is at `command-registry.mjs:2171` | lowest tier is likely config/runner | – | close-with-evidence after a per-phase check |
| ds-3in4yb5thk | discussion (open) | workflow (L1 core guide) + work-driver (pull/drive) | W / D | 2026-11 (created 11-26; last round 11-27) | open | Row 2 leans L1 (core workflow guide). Row 7 is still open. Owner question q-pvl344blv5. Rows 24-25 on status layers | – | p-xz3rns7o52; ds-ipvis4jkpc (paused) | real-work M (shaping) |
| delete-dead-node-execution-closure/p07 | branch | workflow tests | W | 2026-11 (11-25) | stale | `dbc03e9135` is superseded by the p07r rework, which landed as `064280a0c1` with the same intent | – | – | drop |
| s6/p21-del2-wip | branch | work-driver-role files (`fanout-batch`, `operation-choice`, `work-dispatch`) | D | 2026-11 (11-22) | already-done-on-main | The WIP `6174047167` import switch is on main: `src/runner/fanout-batch.mjs:4` imports `loadRunnerConfigForDir, runUnitInHost` from `execution-door.mjs` | – | – | drop |
| D1 | defect | workflow (`propose`) | W | 2026-11 (`3130002d4c`, 11-03) | open (no item records it) | `propose-classify.mjs:25` hard-codes `domains/coding/slice-kinds.yaml`. `propose.mjs:163,222,232,380` hard-code the coding activities `implement-item`, `validate-plan`, `judge-ambiguity` | domain-leak | marketing/council guides cannot use propose | real-work M (could join plan 261125-2137 phase 3, which already touches `propose.mjs`) |
| D2 | defect (model) | work-driver | D | 2026-11 (this scan) | open | Model has `paths: []`, status `planned`. But `component-boundary.md:835,1112-1118` names the driver code as `src/runner/loop.mjs` (1743 lines), `anti-loop.mjs`, `recovery.mjs`, `fanout-batch.mjs`, `operation-choice.mjs` (2460) and `work-dispatch.mjs`. The model gives all of these to runner (tier 7). They import work-state (7): `loop.mjs:69-73`, `fanout-batch.mjs:3`, `work-dispatch.mjs:23-24`, `operation-choice.mjs:16-18` | upward-dependency (if the files moved to tier-6 work-driver, they would depend on tier 7); domain-leak unverified | any tier-6 home for the driver | real-work M (model decision) |
| D3 | defect (doc) | work-driver | D | 2026-10 (`07bd0c594e`) | open | `component-boundary.md:1113` says `src/runner/dispatch/operation-choice.mjs` was "retired … deleted in 07bd0c594". In fact `07bd0c594e` added it at `src/runner/operation-choice.mjs`, and it is live (2460 lines) | – | – | real-work S |

## Unmapped (or owned below or above tier 6)

These rows look like workflow or driver work but fall outside tier 6 under the placement rules:
- **p-99592f2a** (anti-loop infers "a human stepped in" from the role field; origin 2026-07 by -S). The file it changes, `src/runner/anti-loop.mjs:88-128`, belongs to runner (7) in the model, though by role it is work-driver's. Still open: the trigger is still keyed on `role === 'human'`.
- **p-gd3rm7rbvw**: changes the `src/runner/fanout-batch.mjs` templates, so runner (7). Work-driver by role.
- **p-xtwobjzl2i**: the verify checkpoint's durable result is Execution's (tier 5). Workflow only copies it onto the receipt (`case-projection.mjs:290-300`), so the lowest changed tier is 5.
- **wf-physical-rename** (origin 2026-10): renames run-supervisor's "attempt" names, so the lowest tier is 4.
- **p-uz3hc7gz37**: changes `domains/coding/workflows/*.yaml` and the spec, so coding-domain (7).
- **p-24dxhwq7zr**: council cost causes. No code is named, and only the measurement part landed (plan 261118-0936, `done`, `plan.md:125`). Unplaceable.

## Model gaps

- **work-driver has no code in the model.** `paths: []` and status `planned`, yet the boundary doc assigns live runner files to it (D2). Because tier 6 sits below work-state (7), the model's tier for work-driver forces an upward dependency on the lifecycle verbs it must call.
- **workflow's `layer: infra` doesn't fit its decision files** (judgement call). Files that aren't listed as per-file exceptions default to infra, yet `case-admission.mjs` (refusal decisions) and `case-projection.mjs` (milestone fold) hold decision logic. Possible hexagon-violation; should these be use-case or domain exceptions?
- **The spec directory is outside the model's paths.** `docs/platform/workflow/spec.md` is not in workflow's `paths`, while components such as questions and component-authority list their docs directory.
- **Component-boundary doc is stale about operation-choice.** It says the file was deleted; it moved instead (D3).
- **Rows cite a moved discussion.** p-f367pplkhu and p-zhjqb4sxfk cite `docs/discussions/workflow-engine/DISCUSSION.md`, which no longer exists; it moved to `plans/discussions/ds-chw4flstve-workflow-engine` (settled).
- **Spec and model agree on admission ownership.** Spec N14 says "AdmissionPort do Execution Core sở hữu" (Execution Core owns the AdmissionPort). That is consistent: `packages/execution/rust/src/admission/mod.rs:1-3` owns the contract and workflow implements it. No contradiction.
- **Code matches the declared status.** The workflow spec's Implementation line (`spec.md:10`, "coding cutover not done") is consistent with the code, and so is `status: live`.
- **No TODO/FIXME/todo!/unimplemented!** in `src/workflow/` or in the six driver-role runner files.

## Method notes

- Most tier-6 rows cite no `src/workflow` path. I placed them by symbol: guard names, `readCase`, `reserveParentFrame`, refusal codes.
- The Part-B rows (created 10-24) all hinge on one spec, 261023-1619.
- The driver's ownership is ambiguous because its code is assigned by path to runner. I kept those rows in Unmapped rather than guess.
- `opc/scan-lows` carries 1,444 commits that are not on main. I only checked its workflow-touching commits; the branch is already reported elsewhere.
- I could not verify the "20 runs" and "<1 s" clauses without running anything.

## Not reached

- I did not open every phase of 261024-2008 (phases 03-12).
- I did not read the 1,650-line ds-kgfuqa23hi beyond its workflow mentions. They concern `src/state` (tier 7).

tier-6 scan: 27 items (16 rows / 5 plans / 1 discussion / 2 branches / 3 defects), 6 already done, 17 real work