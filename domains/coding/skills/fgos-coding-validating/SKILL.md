---
name: fgos-coding-validating
user-invocable: false
description: >-
  Prove a plan under plans/<dir>/ holds up against real evidence: the reality
  check of a landed draft by a fresh reader, or a dispatched validate-plan
  review. Use before a plan is approved as ready, or when a validate verdict is
  asked for. Examples: "is this plan actually feasible", "check this plan
  against the real repo before building", "does this hold up under proof, or is
  it just plausible".
---

# fgos-coding-validating

Proves `plans/<dir>/plan.md` against repo reality. It is a judgment pass, not a rubber stamp: a plan that merely sounds
plausible is not evidence, and this skill never fabricates a pass to keep the work moving.

## Hard rules

- Do not reopen or reinterpret a decision the discussion locked, or a choice already settled in `plan.md`. Cite the
  decision id or the plan section; never override either here.
- Do not accept plausibility language — "should work", "likely", "probably fine" — as evidence for any row of the
  feasibility matrix. Every row needs a concrete artifact: a file actually read, a command actually run, an existing test
  result, or an official version or doc confirmation.
- Do not plan or re-design the implementation or its verify: the verify the implementer runs and the land gates already
  prove it. This skill's job ends at the verdict.
- Do your own reality-gate and matrix judgment, never as an ad hoc Agent/Task sub-dispatch: inline is the default (Rule:
  capability-routing-rules, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
- Do not move a stage or invent an edge, stage or field to record the verdict.
- An item's `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- A dispatched reviewer (the `validate-plan` operation) writes only the verdict files (`result-1.json` and `report-1.md`)
  at the claim path the prompt names; its caller acts on them. The task-spec `validate-plan` fixes their shape.

## The reality check of a plan

For a plan after its text landed as `draft` and before the owner is asked to approve it for `ready`. A `lane: fast` plan
skips it.

**The reader is a fresh agent that did not write the plan.** The planner starts it with the plan directory and this
section, not its own reasoning. The reader reads the plan and the repo and writes no file: it returns findings, the worst
case and what it could not check. The planner records them in the plan's `## Reality check` section
(`../_shared/plan-contract.md` §3) and gives each finding `accepted:`, `rejected:` or `deferred:`.

The reader does four checks:

1. **Formulas and thresholds.** Replay each one on measurements that already exist (logs, records, timestamps) and state
   the worst case. Where there is none, say so.
2. **Core criteria against the source.** Compare each `[core]` criterion with the text in `source` word by word. Every
   exception or narrowing goes to Beyond the rule, for the owner.
3. **New writes.** For each, name where it runs (host, head, worker sandbox) and prove that it can write there.
4. **Phase size.** Judge whether each phase fits one lead, not only whether phases overlap.

Size it to the plan: a plan with one phase gets the four checks only. A plan with more phases also gets the
[reality gate](#reality-gate) (impact-analysis posture included) and the [feasibility matrix](#feasibility-matrix).
There is no gate and nothing to hand back: each failed row is a finding.

The question that asks the owner for approval states the worst case and what was not checked.

## Reality gate

Score mode fit, repo fit, assumptions, smaller path, proof surface and impact-analysis posture, each PASS or FAIL with a
concrete citation. A FAIL on any dimension returns the plan to `fgos-coding-planning` with the failing dimension named.
Full mechanics, open it before scoring: `references/reality-gate-and-matrix.md`.

Also check the plan's **Authority map** (`../_shared/plan-contract.md` §3) wherever the project has a component authority
model. Run `fgos coding authority locate "<new thing>"` for each row and confirm the map names the row that owns it, or a
`declare: <kind> <id>` with its reason, and a `survivor:` for every overlap. A missing or unproven map is a FAIL: return
the plan. What this review admits, and what still needs the owner's answered question, is set in
`../_shared/plan-contract.md` (Authority map). Where `locate` answers `authority: inactive`, record
`authority: inactive` and go on. A plan row with `at:` is judged by `fgos coding authority check --plan`; the
implementing unit runs `fgos coding authority check --diff <base>` (rule `coding-verification-discipline`).

Also check the plan's **Unattended run** section against the units `ready-plan-runs-unattended` (Rule: in AGENTS.md; set
in .fgos/instructions/effective/rules.json) and `coding-footprint-tracing`
(`domains/coding/instructions/coding-footprint-tracing.md`): resolve each host-step argv with `fgos can-i` and treat
`deny` or no door as not `ready`, and judge whether the footprint trace is complete.

## Feasibility matrix

For every assumption the plan's risk map flagged medium or higher, write a row: assumption / risk / proof required /
evidence found / result. A row with no accepted evidence is an automatic NOT READY. Full mechanics:
`references/reality-gate-and-matrix.md`.

## Verdict

Only `READY` / `READY WITH CONSTRAINTS` / `NOT READY - RETURN TO PLANNING`. A NOT READY returns the plan with the matrix
attached, never softened into a pass because it already took time.

Every defect this pass found — each failed matrix row, each missing or unproven Authority map row, each Unattended-run
gap — is written to the plan's own record before the verdict is handed off, one record per defect, through the Observe
write door, ref'd to the plan:

```bash
fgos metrics record --json - <<< '{"kind":"fgos.plan.defect.found","subject":{"kind":"plan","id":"<plans/dir>"},"attrs":{"fgos.plan.defect.class":"<defect-class>"}}'
```

`<defect-class>` is a short kebab-case name of the kind of defect (`feasibility-row-unproven`,
`authority-map-row-missing`, `unattended-step-ungated`, …), so driving measure 5 counts defects per plan and class
(`domains/coding/observe/definitions/m5-plan-defects.query.json`). The kind is declared by the coding domain itself
(`domains/coding/observe/kinds/coding.json`), never by Observe.

**The write is fail-open and never changes the verdict.** The door answers `written`, `duplicate`, `rejected` or `failed`
and always exits `0`; a refused record is a note in the hand-off, never a reason to retry or hold the verdict back. A
`READY` verdict with no defects writes nothing.

The reader of a landed draft returns its findings instead of this verdict; a dispatched reviewer writes the verdict into
its files; a session validating in line returns it to its caller. With a `consult` needed for a precondition you cannot
resolve from context, use `fgos-researching` and write its finding into the plan.

## Red flags

- accepting plausibility language as a matrix row's evidence
- continuing past a reality-gate FAIL by calling it a minor note
- re-planning or re-designing the implementer's verify
- softening a NOT READY into a pass because the plan already took time
- letting a defect record change, delay or suppress the verdict
- reopening a decision the discussion or `plan.md` already locked, instead of citing it

Violating the letter of the rules is violating the spirit of the rules.

## References

- `references/reality-gate-and-matrix.md` — open it before scoring the gate or writing a matrix row

## Workflow Position

**Typically follows:** `fgos-coding-planning`
**Typically precedes:** the owner's approval (READY), or `fgos-coding-planning` again (NOT READY)
**Related:** `fgos-researching` (the `consult` helper)
