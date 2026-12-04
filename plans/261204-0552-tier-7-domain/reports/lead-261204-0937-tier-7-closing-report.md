# Tier 7 closing report

Plan: `plans/261204-0552-tier-7-domain`. Lead: `head:lead-forgent-261204-0552-tier-7-764db`. 2026-12-04.

## Outcome

All four phases are done. The coding domain declares and writes its scope-check (m4) and plan-defect (m5) kinds, the
domain registry and the unsure verdict have their owning proofs, and the T7 model rows describe the code as it is.
Full gate on the integrated tree: green on tip `9218e39359` (`fgos release check`, ticket `c-31175-1796354581736`: `npm test` exit 0, `cargo test --workspace` exit 0). The first run, `c-28113-1796351854293`, had `npm test` green and `cargo test --workspace` timed out on a cold build.

## What landed

| Phase | Commit on main | What |
|---|---|---|
| 1 | `94000bec41` | `domains/coding/observe/kinds/coding.json` declares `fgos.plan.scope.checked` (subjects `plan`, `phase`; attr `fgos.plan.scope.outcome`) and `fgos.plan.defect.found` (subject `plan`; attr `fgos.plan.defect.class`). The driving and validating skills name the exact `fgos metrics record --json -` call, fail-open. The `unmeasured` rows left m4 and m5; `driving_definitions.rs` asserts their counts on the fixture plan. No file under `packages/observe` changed. |
| 2 | `6fc8c592da` | New test "the unsure verdict the clarifying skill returns is the one its task spec names, and its callers ask the person instead of picking a domain". The existing case "the clarifying vocabulary is exactly the domain directories plus the registry keys that have no directory" stays the owning agreement proof. The skill and task-spec text already agreed, so neither changed. |
| 3 | `41f6b49b7f`, `27d48aa398` (land `49f08904c9`) | `domain-registry-loader` owns `src/state/domain-registry.mjs` and `scripts/build-domain-registry.mjs` (hexagon `kernel`; the build script carries an `infra` exception because it writes files); work-state lost its exception for the file; `group-thinking` points at `core/skills/fgos-group-thinking/`; `coding-domain` has `parent: domain-components`; `T7-domain` names its four components; `definition-load` dropped `workflow` as a consumer, because it reads domains through the T0 door `src/util/domain-dirs.mjs` (`src/workflow/loader.mjs:11`, `src/workflow/propose-classify.mjs:18`); evidence is `src/state/domain-registry.mjs` and `src/runner/work-dispatch.mjs`. The generated views were re-rendered with `authority render`. |

Coverage roots did not need `core/`: `test/architecture.test.mjs` and `test/scripts/doc-health.test.mjs` pass (114/114)
with `group-thinking` on a path outside the roots.

## Acceptance criteria

| # | Mark | State |
|---|---|---|
| 1 | core | met: the kind is declared, the skill names the call, the test asserts m4 rows, `packages/observe` has no diff, and `cargo test -p fgos --test driving_definitions` passes (2/2, the lead's own run). |
| 2 | core | met: the same holds for m5. |
| 3 | debt-ok | **named debt.** No live coding plan has yet been driven through the driving and validating skills on a release that carries the new kinds. It waits on the next activated release after `94000bec41` and on the first coding plan driven through those skills afterwards. The secretary is asked to open the row. |
| 4 | core | met: `node --test test/state/domain-registry.test.mjs` 33/33. |
| 5 | core | met: the model rows are as listed above, and architecture plus doc-health pass with no T7 violation. |
| 6 | core | the source rows p-asahmbn2zs, p-radcgp44uv and p-pgmxt7n7hx are set `done` with their commits. Gate: green on tip `9218e39359` (`fgos release check`, ticket `c-31175-1796354581736`: `npm test` exit 0, `cargo test --workspace` exit 0). The first run, `c-28113-1796351854293`, had `npm test` green and `cargo test --workspace` timed out on a cold build. |

## Footprint widened

Phase 3, criterion 5: `docs/platform/README.md`, `docs/platform/architecture-map.md` and
`docs/platform/system-overview/spec.md` were added with `fgos supervisor widen`. `authority render` rewrites their
generated blocks from the model, and tier 6 carried the same paths for the same reason. The widen reported an overlap
with plan `261204-0825-tier-8-delivery`, which is advice only.

## Friction met

- Both first implement units (phases 1 and 3) hit the 35-minute soft deadline. Phase 1's unit had finished its edits
  and only ran out of time verifying. Phase 3's unit spent the whole window reading and wrote nothing. Phase 3 went
  through once the lead settled the design choices and gave the unit an exact edit list (4 minutes).
- A unit never commits a file that was already dirty when it started (`commit.status: no-changes`, every path listed
  under `preExistingInScope`). The work a deadline-stopped unit leaves on disk therefore cannot be committed by a
  follow-up unit in the same worktree. The lead saved it as a patch and applied it in a fresh worktree
  (`-p01b`), and branched `-p03b` off the phase commit to re-run the render. This works but it is manual.
- The first full gate timed out in `cargo test --workspace` (`npm test` was green), because of a cold workspace build
  in a fresh worktree. The rerun started warm.

## Cleanup for the supervisor

These superseded worktrees hold uncommitted edits whose content reached main through another branch:
- `/home/vantt/projects/forgent-worktrees/261204-0552-tier-7-domain-p01`: the phase 1 edits, delivered by
  `tier-7-domain/p01b` (`94000bec41`).
- `/home/vantt/projects/forgent-worktrees/261204-0552-tier-7-domain-p03`: the rendered docs, delivered by
  `tier-7-domain/p03b` (`49f08904c9`).

Branches `tier-7-domain/p01` and `tier-7-domain/p03` have no commits of their own beyond what landed. Phase 4's
worktree `-p04` is clean.

## For the owner (RUL104: reason and benefit; nothing is done until chosen)

- **p-g7yn3j7q4x (1) and (3).** `workerContractFor` (`src/state/domain-registry.mjs:271`) has callers only in tests,
  and `coding-worker-contract.md` repeats what the registry projects. Wiring it or deleting it, and retiring the doc,
  each leave one source of the worker contract. The pick is which one survives.
- **p-uz3hc7gz37.** A `plan-shaped` milestone in `feature.yaml`/`bugfix.yaml`, size L. It depends on the T6 Part B
  picks p-tqbcrown4m and p-shtdt7wpfh.
- **wf-coding-cutover.** It waits on p-uz3hc7gz37 and on plan validation over real coding cases.
- **STR52, a marketing domain.** A new domain is a new feature, not stabilization.
- **DF4 `DEFAULT_DOMAIN='coding'`** (`domain-registry.mjs:28`). Nine callers rely on it, so dropping the default
  makes an unknown domain an error instead of a silent `coding`.

## Handoffs

- To tier 8: p-g7yn3j7q4x (2), the null guard at `src/runner/work-compat.mjs:159`; the `'fgos-coding-implement'`
  default at `work-compat.mjs:45`; the work-state STR rows; the runner rows; distillery DF6; the
  `docs/platform/runner/` and `docs/platform/work-state/` path gaps.
- To tier 9: the `src/report/knowledge-resolver.mjs` per-file `tier: 7` exception and the enduser-docs source paths.
