# Phase 3: Integration, specs and decision

Capability: `code:implement`.

## Inputs

- `plan.md` here: D1 to D5, criteria 2, 4 and 5; the merged results of phases 1 and 2 on the plan branch.
- `docs/platform/workflow/spec.md:373` (RUL-WF-43) and its decision history ("Work-layer guards the Node runner
  had").
- `docs/platform/run-supervisor/spec.md:411-425` (decision history, D-ADR0086 entry and the release check entry).
- `core/instructions/ready-plan-runs-unattended.md` "Done means others can rely on it" (2).
- `changelog.d/README.md` (fragment scheme); the documentation write door (`fgos doc locate`).

## Footprint

- docs/platform/workflow/spec.md
- docs/platform/run-supervisor/spec.md
- core/instructions/ready-plan-runs-unattended.md
- docs/decisions/index.md
- changelog.d/261218-1502-review-findings-and-red-origin.md
- Regenerated at land, never by hand: AGENTS.md, .fgos/instructions/effective/rules.json,
  packages/git/contracts/mutation-census.v1.json.

## Steps

1. Mint the decision id: `fgos identity mint d-adr --json`.
2. `fgos doc locate "review finding severity blocks merge"` and `fgos doc locate "release check red origin"`. Grow
   the units they return; create no document.
3. Workflow spec: extend RUL-WF-43 with the finding table rule of D2 and D3, and add a decision-history entry under
   the minted id naming row p-fitrhijwu5 and this plan. Edit only outside the generated block.
4. Run-supervisor spec: add `origin` and `noNewRed` to the release check entry, plus a decision-history entry for D4
   under the same id, with the answer to q-qmfoj45uwe. Under option C, state only what phase 1 changed and leave this
   step out.
5. `ready-plan-runs-unattended.md` (2): replace "which measures against the base it is given" with what the gate now
   does ("its report labels each red check's origin, and `noNewRed` is the closing answer"). The meaning of D-ADR0086
   stays unchanged.
6. One `changelog.d/` fragment: reviews grade findings P0 to P3, only P0/P1 block; the release check names where a
   red check came from.
7. `fgos decision-index`, then the full verify below on the plan branch, which holds both phases.

## Verify

```bash
cargo test -p fgos-execution --test all run_result::a_review_claim
cargo test -p fgos-workflow --test admission a_review_or_validate_verdict
cargo test -p fgos-workflow --test definition
cargo test -p fgos-session-host --test all release::
fgos decision-index && git diff --exit-code docs/decisions/index.md
fgos coding test run --base <branch point>
fgos release check --worktree <plan-branch worktree>
```

Pass: every command exits 0 (the decision index leaves no diff after its own commit), and the closing gate shows no
new red against the branch point (`noNewRed` true once phase 2 has landed on the plan branch).

## Rollback

Revert the phase commit; the specs return to their earlier text and the regenerated files are rebuilt at the next
land.
