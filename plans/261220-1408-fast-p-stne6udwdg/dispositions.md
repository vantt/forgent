# Finding dispositions — plan 261220-1408-fast-p-stne6udwdg

## validate-plan (unit-run-1797750801216-bf9348ce, case wf-run-1797750761936-2e7da034)

Finding: acceptance criterion 1 ("covered by its owning test") does not literally hold for a markdown how-to that only a grep check proves.

Disposition: **rejected**.

- Row p-stne6udwdg is a documentation defect (area `documentation`): section 5 of `docs/how-to/measure-a-real-case.md` runs `fgctl` from a fixed `./target/release` path. No code changes, so no code behaviour changes.
- No test in `test/`, `packages/`, `crates/`, `apps/` or `scripts/` references this how-to (searched 2026-12-20), so there is no existing owning test to extend.
- Design principle 8 puts a behaviour's one owning proof at the lowest layer that can observe it. The behaviour here is "the doc names no fixed `./target/release/fgctl` path and resolves `$CARGO_TARGET_DIR/release`, else `target/release`, as `scripts/` release-tree script already does". The slice's verify check on that file is the lowest layer that observes it; a new test file for one doc paragraph would be a second mechanism (RUL104).
- Acceptance criterion 1 is the fast-lane template's wording; it is met by that check plus the domain doctrine's pre-land verification (criterion 2). Neither criterion is narrowed.

## validate-plan round 2 (unit-run-1797751165048-8db51708)

Producer: PASS, the round-1 disposition holds. Reviewer seat finding: the slice's grep-only check proves the fixed path is gone, not that the release-path resolution is present.

Disposition: **accepted**. The slice's verify now also requires the `${CARGO_TARGET_DIR:-target}/release/fgctl` assignment and at least four `"$FGCTL" ` invocations in the file (`slices.json`).

## validate-plan round 3 (unit-run-1797751453796-35f4a10f)

Producer: PASS. Reviewer finding: the file-wide grep does not bind `$FGCTL` to the four section-5 commands, requires no assignment line, and does not check the explanatory sentence.

Disposition: **accepted** for the command wiring. The objective now names the exact assignment line and the four exact command lines, and the verify matches each as a whole line (`grep -qxE`); it passes on a correct sample and fails on the current doc (self-tested). **Deferred to the follow-up review** for the explanatory sentence: it is prose, which no pattern proves; the docs slice's mandatory review-item reads it.

## validate-plan round 4 (unit-run-1797751779195-5344757f)

Verdict PASS from both seats, but the case refused `plan-validated` with `receipt-evidence-missing`: the reviewer's report did not score the six reality-gate dimensions of `domains/coding/skills/fgos-coding-validating/references/bootstrap-and-reality-gate.md` (Step 2). Not a finding about the plan; the next validate prompt names the required form.

Impact-analysis posture for this plan: `impact-analysis: full` (`fgos dispatch decide --for impact-analysis --json` answers `in-process`, `tool.present`, not stale, 2026-12-20). The plan leans on no blast-radius evidence: it changes one markdown how-to and no symbol.

## validate-plan round 5 (unit-run-1797751977984-33031522) and escalation

Producer: PASS with all six reality-gate dimensions scored. Reviewer round 1: "the explanatory sentence has no runnable proof": **deferred** (already deferred in round 3 to the docs follow-up review; prose carries no runnable proof). Reviewer round 2: the producer's report misstated the impact-analysis posture as unavailable: **accepted** as a report error; the posture is `full` (round 4 note) and the plan leans on no blast-radius evidence, so nothing in the plan changes. The case still refused `plan-validated` (`receipt-evidence-missing`: "mode fit" not matched in the reviewer receipt, although the reviewer's `realityGate` object carries it).

Frame left after five validates and one judge: 2 dispatches. Another validate, the writing slice and the gate need 3, so the approved frame (8) is exhausted for this path. Widening it is an owner decision, so per the fast-lane rule the plan is withdrawn and escalated; the worktree `/home/vantt/projects/forgent-worktrees/261220-1408-fast-p-stne6udwdg-plan` is kept (no commits; the slice never ran).

The fix itself is settled and validated in substance: replace the four `./target/release/fgctl` lines in section 5 of `docs/how-to/measure-a-real-case.md` with `FGCTL="${CARGO_TARGET_DIR:-target}/release/fgctl"` plus `"$FGCTL" stage|upgrade|status|verify`, checked by the verify in `slices.json`.
