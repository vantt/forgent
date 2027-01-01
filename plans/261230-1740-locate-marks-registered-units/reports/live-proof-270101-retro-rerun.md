# Live proof: criterion 4 of ds-tdrfqhgen4 (row p-frl6p3k3yq)

Run 2027-01-01 on the activated release (plain `fgos` 0.2.0, release sha256:d68831b4...), which carries `registration` on `fgos doc locate` answers (10 of 10 candidates marked in a direct call, none `unknown`).

## What ran

- `fgos worktree create <worktrees>/270101-1406-live-proof-locate-marks-r1 --branch live-proof-locate-marks/r1 --base origin/main` (tip aaaa183cad, contains c67b870fee).
- `fgos workflow start coding/retro --request <retrospective of plans/261229-1157-resume-keeps-seat-across-drivers> --frame dispatches=3,mutatingDispatches=2,rigorFloor=standard --worktree <r1>` (case wf-run-1798788950805-332bcd79).
- `fgos run <objective> --case <case> --activity compound-learn --capability execute --rigor standard --writes docs,plans/261229-1157-resume-keeps-seat-across-drivers --provider claude --worktree <r1>` (unit run unit-run-1798788959872-8ae0aa36, confined writer under bwrap).

## Result

Two claims. Each carrier was marked `unregistered`, so each became exactly one report line (plan code, path#section, reason); no slip was written, none was handed to attest, none was refused:

- outside the registry: plan:261229-1157-resume-keeps-seat-across-drivers | docs/platform/seat-binding/spec.md#5.4 | already stated (point 6, kept seat compares invocation only when pinned)
- outside the registry: plan:261229-1157-resume-keeps-seat-across-drivers | docs/platform/workflow/spec.md#6. Business Rules | already stated (RUL-WF-47, resume admitted again before first write)

Caged writer and the registry: the writer's `fgos doc locate` answers (both claims, `state: ready`, `partial: false`) carried only `registered` (19 and 5 marks) and `unregistered` (19 and 32 marks); no `unknown`. So the confined writer reads the registry.

## Limits

The sample exercised the report-line path only; no claim landed on a registered page, so an accepted attest was not shown live here (that path is proven by `a_page_locate_marks_registered_is_attested_and_one_it_marks_unregistered_is_refused`). The same plan had an earlier retrospective (slips in plans/261127-1003-h2-step2-core-write-door/reports/records/); this run differs only by the mark. The closing report's "Not checked" item is answered.

Verdict: criterion 4 met.
