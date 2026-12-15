# Phase 12: Specs, the RUL35 supersede, knowledge units, changelog fragment

Docs only. Lands with the code. Follow the documentation write door for every claim (`fgos doc locate` first, grow the
unit that carries it; a new document only through admission).

## Inputs (read first)

- `core/skills/_shared/write-door.md`; `docs/platform/governance.md#decision-scope-to-holder-table` (where a
  decision narrative and a settled fact go); AGENTS.md "Id Minting" (a `d-adr` id needs the network; never invent).
- How a rule is superseded here: `docs/platform/runner/decisions/h-36d872fbb0e5.md` (the "supersedes" record and
  how RUL34 and RUL37 were rewritten in place with the narrative beside them).
- The final behaviour: `plan.md` and phases 1-11.

## Footprint

Modify (each through `fgos doc locate` first):
- `docs/platform/human-gate/spec.md` (complete it: authority, ports `decide`, `ask`, `grant`, `require`, `show`,
  `risk`; subject and frame; the stream and its two types; the three channels, the `via` values that grant and the
  ones that do not, the MCP marker, the same-user limit (Q3 (a)) with both forge routes named: a process of the same OS user can pipe a
  made-up payload into the hook, or call the dashboard with the gateway token it can read; refusal names; config keys `gateBypass.level`,
  `riskPaths`; Node budget: one adapter; doctor coverage: none new; decision history: decision 55, HARDEN's five
  adjustments, Q1-Q4, and the 2026-12-14 revision choices from `reports/validate-redteam-261214.md`).
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`: RUL34 (Iron Law = classes with `ironLaw: true`), RUL35
  superseded by the minted id (no keyword list; risk from facts), RUL37 adds merge consent at the trunk boundary,
  RUL64 unchanged; the decision narrative in the runner's decision holder.
- `docs/platform/runner/spec.md`, `docs/platform/runner/subcomponents/h-f34e0d170d89/spec.md`,
  `h-02842f76ffd2/spec.md` (Data Dictionary 10), `h-2e032393add1/spec.md`: the lines naming
  `src/intake/risk-keywords.mjs`, `src/evolve/iron-law.mjs` and the keyword half of the Iron Law.
- `docs/platform/work-state/spec.md`: gate records G1-G4 stay as the Work park's question and answer; `approved`,
  `gate-approve` and `move --approve` are gone; the `gate` display field; the coverage note that lists
  `gate-approve`/`gate-bypass` as undocumented verbs.
- `docs/platform/workflow/spec.md`: RUL-WF-14 and the `human-consent` row: consent is a door grant; refusal names
  unchanged; RUL-WF-24 unchanged.
- `docs/platform/questions/spec.md`: the `work:` ref form (checked by the gate door that asks), the `post-tool-use`
  hook event and `via: hook:claude`, the tool-result answer route in section 5, the non-goals and the Workflow
  boundary rows updated (gates now ask through this door; this door still does not decide them).
- `docs/platform/herdr-web-dashboard/spec.md` and `docs/platform/ui-spec/operations/F02-approve-a-merge.md`:
  questions needing an answer include gate questions; MCP `answer_work` has no approve; `approve_work` is an agent
  channel.
- `docs/platform/event-store/spec.md` (consumer list, if it enumerates consumers), `docs/platform/component-boundary.md`,
  `docs/platform/system-overview/spec.md`, `docs/reading-map.md` (the `human-gate` row; the lines for the deleted Node
  files go).
- Knowledge units that describe the old mechanism: `docs/knowledge/gate-bypass-config/gate-bypass-config.md`,
  `docs/knowledge/why-gate-bypass-is-shaped-the-way-it-is/gate-bypass-design.md`,
  `docs/knowledge/why-heavy-keywords-matching-moved-from-substring-to-word-bou/why-heavy-keywords-matching-moved-to-word-boundaries.md`,
  `docs/knowledge/produce-failing-test-first-proof-for-an-iron-law-gated-diff/produce-failing-test-first-proof-for-an-iron-law-gated-diff.md`,
  `docs/knowledge/why-fgos-coding-planning-and-fgos-coding-validating-merged-t/why-planning-and-validating-collapsed-into-one-co-adjustment-gate.md`,
  `docs/explanation/gate-bypass-keyword-floor-false-positives.md`: an `## Evidence` line and a corrected statement
  each, or a retirement through the write door where the unit's whole claim is gone.
- Generated, never by hand: `docs/decisions/index.md` (`fgos decision-index`), the doc registry and end-user index
  (their own generators), the component views (`fgos authority render`).
- Create: `changelog.d/261214-human-gate-door.md` (scheme in `changelog.d/README.md`).

## Requirements

1. Mint at build time: `fgos identity mint d-adr --json` for the RUL35 supersede (one id). No network: stop and retry;
   never a placeholder.
2. The changelog fragment, user-facing: `fgos gate check` replaces `fgos gate-check`; `fgos gate-bypass` reads the
   level from config only (legacy file ignored: run `fgos config set gateBypass.level <v>`); approvals count only from
   the Claude `AskUserQuestion` answer, the dashboard, or a terminal that is not an agent session; `fgos gate-approve`
   and `fgos move --approve` are removed; `fgos answer --approve` from an agent session is refused; MCP `answer_work`
   cannot approve; guarded steps (stage advance, materialize, Workflow writing activity, `fgos approve`, `sync-root`)
   refuse without a grant; risk comes from written paths (`riskPaths`), deletions, reach outside the worktree and size,
   not words; the Iron Law no longer reads descriptions; how to add `riskPaths` rows; open Workflow cases and parked
   items ask once more after upgrade.
3. Baselines: `scripts/check-decision-codes.baseline.json` and `scripts/check-decision-citation-drift.baseline.json`
   change only where a cited path was deleted.

## Steps

1. Mint the id.
2. Human-gate spec; runner RUL34/35/37 and the decision narrative; other area specs; questions spec.
3. Knowledge units and the explanation through the write door.
4. Reading map, system overview, component boundary; regenerate the decision index, doc indexes and authority views.
5. Changelog fragment.

## Verify

```bash
node scripts/check-decision-codes.mjs
node scripts/check-decision-citation-drift.mjs
node scripts/check-decision-supersession.mjs
node scripts/doc-health.mjs
fgos authority render --check
rg -n "risk-keywords|gate-bypass\.mjs|gate-approve|gate-check|iron-law\.mjs" docs/platform docs/knowledge docs/reading-map.md
```

Pass: every check passes; the `rg` prints only decision-history lines that describe the past.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| No network at mint time | M x L | Retry; the branch waits; never a placeholder id |
| A doc check fails on a deleted path cited in history | M x L | History is not edited; the baseline line changes only for the deleted path |

## Rollback

`git revert` of the phase commit. A minted id that ends unused is released with `fgos identity mint d-adr --release
<n>` only while it is the counter's tip; otherwise it stays burned (identity spec 4a).

## Deviations (implementation, 2026-12-15)

- **Minted id:** `fgos identity mint d-adr --json` answered `D-ADR0091` (network up). Its narrative is the last section of
  `docs/platform/runner/decisions/h-36d872fbb0e5.md`; RUL34, RUL35 (marked superseded in place) and RUL37 (merge consent
  added) are rewritten in `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`. No `state.decisions` record was
  written for it (`fgos decision` is a store write from a worktree on a branch not yet landed); `fgos decision-index
  --check` passes as is. Recording it is left to the land machine if the index should project it.
- **Write door.** `fgos doc locate` was run for the main claim (index still embedding, `partial: true`, text-only
  answers; candidates were the six listed knowledge units and the human-gate spec, no extra carrier). Every unit was
  grown, none created or retired. Knowledge units got a "Current state (2026-12-15)" correction under the title and one
  `## Evidence` line each; two more units than listed were grown because their whole claim describes the removed
  mechanism (`recordgateapprove-contract.md`, `why-cooks-never-auto-approve-prose-lost-to-gate-bypass.md`). No unit was
  retired (`fgos doc retire` is a registry write; the corrected statement keeps each history readable).
  `fgos knowledge attest` was not run: it records against committed paths on main, which this branch is not yet.
- **Deleted paths in current-claim lines** are written unbacktick'd or pinned to the deleting commit (`414bfbaf0a` for
  `risk-keywords.mjs`/`iron-law.mjs`, `6fc5f3bff2` for `gate-approve`), as doc-health requires; history lines are
  unchanged. No baseline file changed (`check-decision-codes`, `check-decision-citation-drift`).
- **Also edited beyond the listed footprint (all under `docs/`):** `config/spec.md` (legacy file no longer read;
  `riskPaths`), `git/spec.md` section 18 item 8 (reopened for gated Workflows, pointer), the host-invocation-routing
  spec, roadmap and verification rows naming the deleted `src/state/gate-bypass.mjs`, `platform-foundations.md` (one
  evidence line), runner `h-37aced3896a8`, `operations/h-51f5cd7279fd.md` (the Iron Law operation rewritten),
  `docs/how-to/measure-a-real-case.md` (interventions source, phase 11's note), `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`
  (regenerated by `node scripts/render-doctor-howto-tables.mjs` for phase 5's hook row; fixes
  `test/setup/registrations.test.mjs`), and the generated `docs/platform/README.md` and `component-boundary.md` views
  (`fgos authority render`; they still listed the deleted `src/evolve/`).
- **Open owner question documented, not decided:** a gated Workflow outside a repository (human-gate spec section 11,
  recommended default A: refuse at `workflow start`, naming `git init`). No q- id was asked (no store writes in this run).
- **Known gap recorded** in the human-gate spec section 8 from phase 10's finding: `fgos discover <id> --verdict clear`
  from step `exploring` advances without `require`; phase 13 decides.
- **Checks:** `doc-health` 0 findings; `check-decision-citation-drift` no new findings; `check-decision-supersession`
  exits 0 (its corpus is retired); `fgos authority render --check` clean; `fgos convention check` on the 35 changed
  paths 0 violations; `plan-contract-check --plan` ok; `fgos decision-index --check` ok;
  `test/setup/registrations.test.mjs` 54/54, `test/scripts/doc-health.test.mjs` and `prepare-release.test.mjs` 26/26.
  `check-decision-codes` reports 245 findings, all in `test/` test names this phase does not touch (pre-existing against
  its baseline; not this phase's).
