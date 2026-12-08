# M1 widen repro (p-6rrwwlke77)

Criterion 7, debt-ok. Attempt: a pending `supervisor widen` on a running plan, then the footprint the lead's request
route sends for a land.

Result: not reproduced on this tree. The request route (`src/session-host/head-request.mjs` `planOfCaller`) asks the host
for `supervisor footprint <dir>` and sends exactly that answer. The host's `run_footprint`
(`apps/fgos/src/wiring/supervision.rs`) answers `plan.footprint` from the portfolio reader, which already joins the
pending widens (`portfolio::effective_footprint`); no second join happens in JS. The owning proof is
`supervisor_widens_of_one_phase_wait_as_pending_footprint_without_a_main_commit` in
`apps/fgos/tests/supervision_verbs.rs`: after two widens the footprint lists every added path. It now also asserts the
same footprint after the plan turns `done` on main.

The 2026-12-05 symptom (widened paths missing from the sent `--footprint`, then `plan-not-found` after the plan went
`done`) had two causes: the footprint half predates the pending-widen store; the `plan-not-found` half was
`planOfHead` resolving live plans only, fixed here (a unique `done` plan resolves when no live plan matches).
Branch `stabilize-land-door-gate-and-reads/p06` tip `afa4488796` was not needed.
