---
contract: plan-v1
title: "The land door runs the layering check on the diff again"
status: done
lead: head:lead-forgent-261209-1124-land-gate
base: 22441939b146466bfa1f094682f3ce59c7dd0ecc
priority: P1
host: fg-server-sqs7es
blockedBy: []
created: 2026-12-09
source:
  - p-m6gudauaug
  - plans/261209-1119-component-authority-every-stage/plan.md
footprint:
  - plans/261209-1124-land-gate-runs-layering-check/**
  - .fgos/config.yaml
  - changelog.d/component-authority-land-gate.md
---

# The land door runs the layering check on the diff again

Split out of plan `261209-1119-component-authority-every-stage` (row `p-m6gudauaug`) so that its one owner question
holds nothing else.

## Outcome

`land.gates` runs `fgos authority check --diff {base}` for code paths again, so a land that adds an import edge
breaking a layering rule is refused, as plan `261205-2102-component-authority-active-gate` decided (D1, owner answer
q-ibpo55wijp A).

Prior art: commit `1feceaae4` added the gate (`npm run fgos:dev -- authority check --diff {base}`); commit `f4422d831`
(2026-12-07) removed it because the release active then did not substitute `{base}` and every code land was refused,
and said to add it back after the next release. Nobody did. The release activated 2026-12-09 11:10 serves
`fgos authority check --diff`. Reused: the removed entry, its paths and its `@fgos:why`. Changed: it runs the
activated host instead of `fgos:dev`, which builds the working tree on every land.

## Acceptance criteria

1. [core] `fgos config get land.gates --json` holds exactly one entry running `fgos authority check --diff {base}`, with
   `when` `src/**`, `bin/**`, `packages/**`, `apps/**`, `domains/**`, and the land of this plan's own branch lists the
   gate in its outcome.
2. [core] Before the entry lands, the activated host refuses a violating diff in a scratch linked worktree (phase 1
   step 2), recorded in `reports/`.

## Non-goals

- Any other `land`, `land.gates` or `release` change; any change to the land door's code (`packages/git/rust/src/land.rs`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| land gate runs `authority check --diff {base}` again | component-authority | survivor: land.gates in .fgos/config.yaml; retired: none (restores commit 1feceaae4) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Land gate runs the diff check again](phase-01-land-gate-restored.md) | - | .fgos/config.yaml, changelog.d/component-authority-land-gate.md | 1 | done |

One phase, one config hunk; nothing to run in parallel.

## Unattended run

### Host steps
None.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The phase changes `land.gates`, under the protected config key `land` | q-2afhok23um (answered A, 2026-12-09) |

### Split
One phase: the change is one config entry with a one-hunk revert.

## Owner questions

- q-2afhok23um: The land door has not run the layering check since 2026-12-07: may the plan put the gate back in
  land.gates? Answered A on 2026-12-09: put the gate back after a proof.

## Risks and rollback

- **Every code land is refused again** (the 2026-12-07 failure): step 2 proves the activated host first; if it fails,
  the phase stays parked with the reason in its report.
- **Overlap:** plan `261207-1719-speed-stability-umbrella` lists `.fgos/config.yaml`; the phase lifts only when that
  plan is `done` or no longer holds the file.
- **Rollback:** remove the one gate entry and land it; nothing else changes.
