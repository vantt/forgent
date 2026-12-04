# Tier 6 (workflow) closing report

Lead: `head:lead-forgent-261204-0149-tier-6-1195b`. Date: 2026-12-04. Plan: `plans/261204-0149-tier-6-workflow/plan.md`.

## Outcome

All five phases are done, and the full gate is green on the merged tree: `fgos release check` ticket
`c-26206-1796342633832` at `c68dc41f42` passed `npm test` (6663 tests, 6636 pass, 0 fail, 27 skipped) and `cargo test
--workspace`. The merged tree landed on main as `8f8b0f24f0`.

| Phase | Landed | Notes |
|---|---|---|
| 1 Propose takes its domain from the guide | `ec66a438af` | one review round; `domainCatalog` gained `sliceKindsPath` (widened `src/util/domain-dirs.mjs`, its test, `test/workflow/propose-validate.test.mjs`) |
| 2 The tested digest travels from verify to the receipt | `a75edd8e2f` | two review rounds; widened the custody route `apps/fgos/src/wiring/execution_routes.rs`, `packages/execution/rust/src/loops/verify.rs`, `test/workflow/case-verbs.test.mjs` |
| 3 The case-close prune test has its proof | `a1318a1471` | report only; code unchanged |
| 4 The workflow model row says what the code is | `f97fa4e9f1` | reviewed by the lead (model and docs only) |
| 5 Integrate, gate, close | `8f8b0f24f0` | first gate red on three regressions from this plan, fixed, second gate green |

## Criteria

1. [core] Met. `rg -n 'domains/coding' src/workflow` and the three-literal `rg` on `propose.mjs` print nothing (checked
   in the phase 1 worktree after the fix round). The non-coding fixture domain, the coding result and the named
   refusals (`slice-table-missing`, `guide-activity-missing`, `guide-activity-ambiguous`) are tested in
   `test/workflow/propose*.test.mjs`. `test/architecture.test.mjs` passed in the phase 1 land and in the full gate.
2. [core] Met. The tested digest is taken in `verify_unit` (`unit_run/run.rs`) and in the gate's custody route, both
   through the engine's `tested_tree_digest`, before and after verify, and kept only when they match. The port copies
   it and computes none. `readCaseProjection` reads an achieved delivery milestone `stale` when its tested write scope
   has changed. Proofs: `packages/execution/engine/tests/unit_run.rs`, `test/workflow/case-admission-port.test.mjs`
   (stale through the real reader), `test/workflow/case-verbs.test.mjs` (engine digest equals `digestSubject` through
   the real door; an edit after the gate reads back stale).
3. [core] Met. 20 of 20 solo runs passed (`reports/phase-03-report.md`), and no code or assertion changed.
4. [debt-ok] Partly met, the remainder is named debt. The case passed in both full-suite runs this plan made (gate
   `c-23094-1796341167873`: pass, 2096 ms; gate `c-26206-1796342633832`: pass, 2738 ms). That is 2 of 20; the remaining
   18 full-suite runs are debt on `p-tgzw6xmsru`, which stays open for that count only.
5. [core] Met. The `admission-peer.mjs` exception is gone, `docs/platform/workflow/` is in workflow's paths,
   `T6-workflow` names its component, and `component-boundary.md` gives the live `src/runner/operation-choice.mjs`.
   The rendered authority views were regenerated in phase 5. The architecture and doc-health tests passed in the
   phase 4 land and in the full gate.
6. [core] Met. Rows below; the gate is green.

## Rows

- `p-5w4uk2axh5`: done (`ec66a438af`, `f97fa4e9f1`, `8f8b0f24f0`). The row's title says "split admission-peer by role".
  No split was needed: the file is an adapter, which is the component's default `infra`, so removing the held
  exception met the Done-when.
- `p-xtwobjzl2i`: done (`a75edd8e2f`, `8f8b0f24f0`).
- `p-tgzw6xmsru`: stays open. The cause did not recur: 20/20 solo runs and 2/2 full-suite runs passed. Remaining:
  18 full-suite runs (criterion 4, debt-ok).
- New `p-at4duwbwe3` (opened by this lead): measure and bound the tree hashing that `readCaseProjection` now does for
  delivery milestones on every read. It also records that a conflicted sync widens the tested scope (fails closed).

## Review dispositions

- Phase 1: 2 findings accepted and fixed (an ambiguous guide role is refused by name; the slice-kinds path comes from
  the domain door). 3 rejected: injection coverage was enough, a missing coding table is a broken install, and a
  process-lifetime cache is right for a CLI. A recheck confirmed both fixes. 2 later nits rejected: the filename in a
  message is display text, and exact-id narrowing fails safe.
- Phase 2: 5 findings accepted and fixed: the gate path carries the digest, staleness is read in production, parity is
  proven through the real door, the digest is taken before and after verify, and the Rust is rustfmt-clean. The digest
  rule is owned by `digestSubject` in Node; Rust implements the same rule at verify time, with parity proven through
  the gate test. Not adding a native route was a choice (RUL104). A recheck confirmed all of it. Of its new points, one
  was accepted and fixed (the subject comes only from the accepted settle). Two were deferred to `p-at4duwbwe3`:
  hashing cost, and a conflicted sync's wider scope. One was noted with no change: after a land removes the worktree,
  a delivery milestone is no longer checked for staleness. Outcome 2 as written is met.
- Phase 5 (gate): 3 regressions from this plan were fixed, none by weakening a test. The authority views were stale
  after phase 4. Case-door fixtures carried made-up digests that the real staleness read now rejects. A pass with no
  tested digest had lost its `receipt-missing` refusal; it is now carried on the settle as an additive `refused` field.

## Run frictions

- Both gemini accounts were quarantined (`provider-capacity.lease-conflict`). The units fell back to deepseek, which
  was stopped by `output-limit` (phase 1, ~28.8 MB of streamed thinking) and `soft-deadline` (phase 2) with nothing
  written. I reran them with `claude` as the soft preference, which is reason 2, a stronger model.
- Workers cannot run the full workflow suite in their sandbox: `bwrap` has no user namespaces, and
  `full-suite.lock` sits on a read-only filesystem. The land and the release check ran those tests on the host.

## For the owner (no question asked; each needs your pick before anyone plans it)

- The Part B rows of spec `261023-1619`: `p-tqbcrown4m`, `p-shtdt7wpfh`, `p-3u7ntmlhyz`, `p-djznnfrbbe`,
  `p-lwdpukgwhd`. Each needs a decision first: which door writes consent; a new guard primitive; who validates
  locators; whether shipped playbooks rely on receiptless `step.complete`; what assessor provenance means. Benefit:
  the receipt/consent chain becomes complete. `p-3u7ntmlhyz` (freshness) can now build on the tested digest recorded
  at verify time.
- `p-zhjqb4sxfk`, `p-xz3rns7o52`: wait on `q-pvl344blv5` / the paused discussion `ds-3in4yb5thk`.
- Plan `261030-1029` (a new `fgos-gate` crate with no model row): the supervisor should hold its admission until you
  confirm a new component.

## Cleanup for the supervisor

- The worktree `/home/vantt/projects/forgent-worktrees/release-check-chk-c-26206-1796342633832` was kept after the
  green release check ("fgos worktree remove: the host ended with exit 1"). It is detached at `c68dc41f42`, which is
  delivered (on main through `8f8b0f24f0`).
- All five phase worktrees were removed by their lands. Branches `tier-6-workflow/p01`..`p05` are delivered.

## Against the tier's "stable and done" (§6 of `ds-mqxkeqf44j`)

- Every scanned item has a disposition: the table in `plan.md` plus the rows above.
- No plan of the tier runs without a live lead: this plan ends `done`.
- No unowned unmerged branch touches workflow paths from this plan. The kept check worktree is delivered.
- The owning tests pass on main (full gate green).
- The component-authority gate: the architecture test and `authority render --check` pass, and the workflow paths show
  no violation.
- Real-work items: done, or recorded as debt (`p-tgzw6xmsru` count, `p-at4duwbwe3`). Owner picks are listed above.
