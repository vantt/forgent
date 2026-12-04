---
contract: plan-v1
title: "Tier 7 closes: the coding domain writes scope-fidelity and plan-defect records, the domain registry and the unsure verdict have their owning proofs, and the T7 model rows say what the code is"
description: "Step 8, tier 7, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of T7-domain (domain-components, domain-registry-loader, coding-domain, group-thinking) that no other plan owns and that need no owner pick or live-only proof, re-checked on main 2026-12-04 at 4c22877841. Phases 1 and 2 share no file with running tier 6; phase 3 holds on tier-6 phase 4."
status: running
priority: P2
blockedBy: []
base: 26a0adfc4c37d7e033773ec287c03dd75ed15f1b
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-7.md
  - plans/standing-orders.md
  - p-asahmbn2zs
  - p-radcgp44uv
  - p-pgmxt7n7hx
created: 2026-12-04
footprint:
  - plans/261204-0552-tier-7-domain/**
  - domains/coding/observe/kinds/**
  - domains/coding/observe/README.md
  - domains/coding/observe/definitions/m4-scope-fidelity.query.json
  - domains/coding/observe/definitions/m5-plan-defects.query.json
  - domains/coding/skills/fgos-coding-driving/SKILL.md
  - domains/coding/skills/fgos-coding-validating/SKILL.md
  - apps/fgos/tests/driving_definitions.rs
  - test/fixtures/observe/driving/**
  - test/state/domain-registry.test.mjs
  - core/skills/fgos-clarifying/SKILL.md
  - core/task-specs/fgos-clarifying.md
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/layers.yaml
  - packages/component-authority/model/contracts.yaml
  - test/architecture.test.mjs
  - docs/platform/component-boundary.md
  - plans/backlog/p-asahmbn2zs-*.md
  - plans/backlog/p-radcgp44uv-*.md
  - plans/backlog/p-pgmxt7n7hx-*.md
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/system-overview/spec.md
lead: head:lead-forgent-261204-0552-tier-7-764db
host: fg-server2-jdp2bv
---

# Tier 7 closes: the coding domain measures itself, the registry and the unsure verdict are proven, the T7 rows are true

This is step 8, tier 7, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-04,
with tier 5 done and tier 6 (`261204-0149`) running. Tier 7 is the stack value `T7-domain`: `domain-components`
(`domains/`), `domain-registry-loader` (no paths today), `coding-domain` (`domains/coding/`) and `group-thinking`.
`src/state/domain-registry.mjs` sits in work-state's directory under a per-file `T7-domain` exception, so its rows
are tier 7. Work-state, runner, supervision and documentation are `T8-delivery`: their rows wait for tier 8 even when
the scan of tier 7 named them.

**Scope.** Every open backlog row whose fix site sits in a T7 component, crossed with `scan-tier-7.md` and the
closing reports of tiers 2-6, re-checked on main at `4c22877841` (2026-12-04). Earlier tiers handed no row to tier 7:
tier 6's left-out table names p-uz3hc7gz37 and wf-coding-cutover, both owner picks (below). Option A of the standing
order assigns no row to tier 7 (it names only p-x27xexadzk, supervision, and p-rx55njw5fq, git). p-pgmxt7n7hx is half
landed (the vocabulary at `3b75a94ea0`/`59340f96c1`, the unsure verdict at `7282fa8b89`/`6138c9ffb3`); what is left is
its owning proofs. Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-g7yn3j7q4x | (1) wire or delete `workerContractFor` (`domain-registry.mjs:271`, called from tests only) and (3) retire `coding-worker-contract.md` against the registry projection are owner picks (which survives); (2) the null guard at `src/runner/work-compat.mjs:159` is runner, T8. Listed in the closing report |
| p-uz3hc7gz37 | an owner question (a `plan-shaped` milestone in `feature.yaml`/`bugfix.yaml`), size L, and it depends on the T6 Part B rows p-tqbcrown4m and p-shtdt7wpfh, themselves owner picks |
| wf-coding-cutover | waits on p-uz3hc7gz37 and on plan validation over real coding cases; owner pick plus live proof |
| STR52 (a marketing domain) | a new domain is a new feature, not stabilization (RUL104); owner pick |
| DF4 `DEFAULT_DOMAIN='coding'` (`domain-registry.mjs:28`) | nine callers rely on it; dropping the default is an owner pick. Its other half, `'fgos-coding-implement'` at `work-compat.mjs:45`, is runner, T8 |
| scan items whose fix site is now T8 (work-state STR rows, runner rows, distillery DF6, the `docs/platform/runner/` and `docs/platform/work-state/` path gaps) | not a T7 component; tier 8 |
| `src/report/knowledge-resolver.mjs` per-file `tier: 7` exception, enduser-docs source paths | the files live in a tier-9 directory; tier 9 settles them |
| p-3u7ntmlhyz, p-djznnfrbbe | T6 Part B owner picks (tier-6 plan) |

## Outcome

1. **The coding domain writes scope-fidelity records.** The coding driving layer declares `fgos.plan.scope.checked`
   in its own `domains/coding/observe/kinds/` file and writes one record per checked phase through the Observe write
   door (`fgos metrics record`), ref'd to the plan and phase; the m4 definition answers rows on a fixture plan; no
   Observe source file changes (p-asahmbn2zs).
2. **The coding domain writes plan-defect records.** The plan validation step declares `fgos.plan.defect.found` in the
   same domain kinds directory and writes one record per defect through the write door, ref'd to the plan; the m5
   definition answers rows on a fixture plan; no Observe source file changes (p-radcgp44uv).
3. **The domain registry and the unsure verdict have their owning proofs.** One owning test shows the registry and
   `domains/` name the same domains from one source; one owning test shows `fgos-clarifying` returns an explicit unsure
   verdict and that its callers ask the owner on it rather than guessing a domain (p-pgmxt7n7hx remainder).
4. **The T7 model rows say what the code is.** `domain-registry-loader` owns `src/state/domain-registry.mjs` and
   `scripts/build-domain-registry.mjs`, and work-state loses the per-file exception that held it; `group-thinking`
   points at its source `core/skills/fgos-group-thinking/`, not the projection; `coding-domain` has `parent:
   domain-components`; the contract `domain-registry/definition-load` has no consumer above-tier edge that the model
   cannot explain; `T7-domain`'s meaning names its four components; the T7 text of `component-boundary.md` matches
   (scan model gaps).

## Acceptance criteria

1. [core] `domains/coding/observe/kinds/` declares `fgos.plan.scope.checked` with `plan` and `phase` subjects;
   `fgos-coding-driving/SKILL.md` names the exact `fgos metrics record` call; `apps/fgos/tests/driving_definitions.rs`
   no longer lists m4 as `kind-undeclared` and asserts m4's count rows on the fixture plan; `git diff --stat <base>
   -- packages/observe` is empty; `cargo test -p fgos --test driving_definitions` passes.
2. [core] The same for m5: `fgos.plan.defect.found` declared, `fgos-coding-validating/SKILL.md` names the call, the
   test asserts m5's rows on the fixture plan; no Observe source file changes; the test passes.
3. [debt-ok] A live coding plan run whose driving and validating steps write m4 and m5 records that `fgos metrics
   query --def domains/coding/observe/definitions` answers. Debt-ok: it needs a real coding plan driven through those
   skills after the release that carries them is activated; the closing report names the first run that does, or the
   wait.
4. [core] `test/state/domain-registry.test.mjs` holds one test per behaviour: registry vs `domains/` agreement (the
   existing case at about line 294, kept as owner), and the unsure verdict plus callers asking (new case, over the
   compiled registry and the task spec/skill text it reads); `node --test test/state/domain-registry.test.mjs` passes.
5. [core] `components.yaml`: `domain-registry-loader` paths name `src/state/domain-registry.mjs` and
   `scripts/build-domain-registry.mjs`; work-state has no exception for `domain-registry.mjs`; `group-thinking` paths
   name `core/skills/fgos-group-thinking/`; `coding-domain` has `parent: domain-components`; `layers.yaml`
   `T7-domain` names the four components; `contracts.yaml` `domain-registry/definition-load` consumers carry no
   unexplained upward edge; `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs` passes with no
   violation in T7 paths.
6. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report.
   `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
   worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. `test/node-files-baseline.txt` only shrinks.
- Any change under `packages/observe/` (the rows forbid it) or to the land door (T8): the producers live in the
  domain, so core stays domain-free.
- Changing the hexagon rule (report-only by `q-rvwbfgqkyh` A).
- A new domain, a new component or a new verb.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Domain observe kinds (`fgos.plan.scope.checked`, `fgos.plan.defect.found`) | coding-domain | survivor: the release payload's `domains/**/observe/kinds/*.json` load (Observe spec §122-124); retired: the `unmeasured` reason rows of m4 and m5 |
| Records written from the driving and validating skills | coding-domain | survivor: the write door `fgos metrics record`; nothing new in Observe |
| Unsure-verdict proof | domain-registry-loader | survivor: `clarifyingDomainVocabulary` and its test file; nothing retired |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The coding domain writes scope-fidelity and plan-defect records](phase-01-driving-measures-m4-m5.md) | - | domains/coding/observe/kinds/**, domains/coding/observe/README.md, domains/coding/observe/definitions/m4-scope-fidelity.query.json, domains/coding/observe/definitions/m5-plan-defects.query.json, domains/coding/skills/fgos-coding-driving/SKILL.md, domains/coding/skills/fgos-coding-validating/SKILL.md, apps/fgos/tests/driving_definitions.rs, test/fixtures/observe/driving/** | 1 | done |
| 2 | [The domain registry and the unsure verdict have their proofs](phase-02-registry-and-unsure-proofs.md) | - | test/state/domain-registry.test.mjs, core/skills/fgos-clarifying/SKILL.md, core/task-specs/fgos-clarifying.md | 1 | done |
| 3 | [The T7 model rows say what the code is](phase-03-model-rows.md) | 1, 2 | packages/component-authority/model/components.yaml, packages/component-authority/model/layers.yaml, packages/component-authority/model/contracts.yaml, test/architecture.test.mjs, docs/platform/component-boundary.md, `docs/platform/README.md`, `docs/platform/architecture-map.md`, `docs/platform/system-overview/spec.md` | 2 | ready |
| 4 | [Integrate, gate, close the rows](phase-04-integrate-and-gate.md) | 1, 2, 3 | plans/261204-0552-tier-7-domain/reports/**, plans/backlog/p-asahmbn2zs-*.md, plans/backlog/p-radcgp44uv-*.md, plans/backlog/p-pgmxt7n7hx-*.md | 3 | draft |

Phases 1 and 2 share no file and may run at once. Phase 3 follows them (it describes the final code). Waves state
only what may run together; the lead starts no more phases at once than the machine's capacity allows (one release
gate per machine). Capabilities: phases 1-3 `code:implement`, phase 4 `code:test`.

**Dependence on tier 6 (`261204-0149`).** Phases 1 and 2 do not depend on it: no tier-6 phase touches `domains/`,
`apps/fgos/tests/driving_definitions.rs`, the clarifying skill or `test/state/`. So the supervisor may admit this plan
into the second slot while tier 6 runs. Phase 3 holds, written as `draft` with a Hold line (not parked, p-qo6dsjzbfu):
it shares `components.yaml`, `layers.yaml` and `component-boundary.md` with tier-6 phase 4, and lifts once that phase
has landed. Phase 4 closes the tier only after it, so tier 7 is checked after tier 6's code lands (D4).

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-0552-tier-7-domain` and `fgos resource-check
--plan plans/261204-0552-tier-7-domain`.

Prior art reused: the domain kinds load of the release payload (Observe spec, `apps/fgos/src/wiring/observe_declarations.rs`);
the write door `fgos metrics record`; the driving fixture `test/fixtures/observe/driving/`; `clarifyingDomainVocabulary`
(`src/state/domain-registry.mjs:175`) and its test. Missing and added: two kind declarations and their callers.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, no new component, no `protectedConfigPaths` key. The domain kinds
directory is a load path the Observe spec already names; moving paths between existing components and adding a
`parent` edits existing rows. Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. The model phase holds on a named tier-6 landing rather than
blocking the plan. Each phase is internal code and text with no state outside the repository (the fixture records
live in the test tree), so the reverse path is a revert of its merge.

## Owner questions

None asked here. The closing report lists for the owner, with reason and benefit (RUL104): p-g7yn3j7q4x (1) and (3),
p-uz3hc7gz37, wf-coding-cutover, STR52 and DF4's `DEFAULT_DOMAIN`.

## Risks and rollback

- **The installed host does not load domain kinds.** Phase 1 checks that the staged payload carries
  `domains/coding/observe/kinds/`; if it does not, the phase stops and reports it as a T3/packaging gap rather than
  changing Observe (the rows forbid it).
- **A skill writes a record the door rejects.** The door is fail-open: a rejected record never changes the step's
  result, and it is counted in the writer's health; the fixture test pins the record shape the skill text names.
- **Moving `domain-registry.mjs` to its own row trips an import guard.** Phase 3 runs `test/architecture.test.mjs`
  first and either sets the row's hexagon to what the file is or keeps a reasoned exception; it never copies code.
- **Held phase.** If tier 6 stalls, phases 1 and 2 still land; phase 3 waits and the closing report names the wait.
  Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
