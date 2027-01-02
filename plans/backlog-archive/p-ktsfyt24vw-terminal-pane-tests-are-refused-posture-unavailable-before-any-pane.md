---
id: p-ktsfyt24vw
title: "The herdr pane-lifecycle tests are refused posture-unavailable before any pane starts (run-supervisor, priority medium; source: start-context lead, fg-server, 2026-11-27)"
status: done
priority: P2
area: run-supervisor
created: 2026-11-27
---

# Why

`test/run-supervisor/terminal-cutover.test.mjs` (8 of 10) and `terminal-crash-matrix.test.mjs` (1 of 1) fail on main,
and on `f68937f41` before them. Each `startController` run of `test/run-supervisor/support/terminal-harness.mjs` ends
at once with outcome `policy-refusal`, reason `posture-unavailable`: `executor "seat" has no invocation that can carry
this seat's posture`. The test then times out waiting for an attempt directory that is never made.

A `fgos run` session never sets `postureAtLaunch`. So `resolve_posture_invocation`
(`packages/execution/rust/src/executor_model.rs`) requires a confined invocation with a registered, enabled bwrap
backend, for a writer seat as much as for a read-only one. Three changes were tried on fg-server and are not landed;
each alone still gave the same refusal:
- giving the controller's invocation `confinement: { backend: "bwrap" }`;
- making the unit a writer in a linked worktree;
- creating the project with `confined: true`, which registers the backend.

The two confined tests that pass start through `startFgosRun`, whose executor is built differently: two invocations,
a credential store, `HERDR_ENV`.

# Done when

The pane-lifecycle cases reach their pane again. Either the harness's controller executor is built the way a passing
confined run is, or the posture rule for these launches is settled and the harness follows it. Both files then pass
on a machine with herdr's fake and bwrap.

## Progress (2026-11-27, fg-server)

Found and landed: `fgos run` launches a seat only through an invocation a registered bwrap backend confines. The
controller's executor therefore now has the shape of a passing confined run:
- the project's own wrapper command;
- `confinement: {backend: bwrap}`;
- a credential store;
- `HERDR_ENV`;
- a confined project.

A read-only unit's evidence is the report beside its claim, so the fixture writes `report-1.md` and no longer changes
the repository. Results:
- `terminal-crash-matrix` passes (1 of 1);
- `terminal-cutover` went from 2 to 4 of 10 passing;
- `terminal-fallback`, `cancel-registry`, `crash-matrix-adopt-resume` and `run-brief-not-delivered` are unchanged
  and pass.

Left, each needing its case redesigned for confinement:
- Two cases read the agent's notes (`agent-env.json`) after the run settles, but a confined agent writes them in its
  private home, which `finalize-home` removes at settlement. They must read them while the run is live, as the
  confined case does.
- Three cases (never started, limit screen, trust prompt) now fail on their own assertions about the run's exit.
- One case (`invocations[]` declared flat) still waits for the brief.

## Done (2026-11-27, fg-server)

The remaining cases were adapted, and `terminal-cutover` (10 of 10) and `terminal-crash-matrix` pass:
- the agent's notes are read while the run is live;
- the never-started, limit-screen and trust-prompt cases assert the run door's documented exit codes (11, 10, 13);
- an executor declared by `invocations[]` gives the harness its first invocation's fields.

# Notes

Row added in 2a513ab171 without this section; the section was added so the backlog index builds.
