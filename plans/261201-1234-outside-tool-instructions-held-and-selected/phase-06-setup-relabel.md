# Phase 6: Setup relabels a changed digest through the run door

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `code:implement`. Wave 4, after phases 2 and 4. Runs beside phase 7.

Written in Rust, inside the host's outside-text route. The guard of plan `261201-1155-no-new-node-files-guard`
(`test/node-files-baseline.txt`, checked in `test/architecture.test.mjs`) turns `npm test` red for a new
`src/**/*.mjs` file: new code is Rust. An earlier draft of this phase added `src/setup/outside-labels.mjs`; that file
is not written. Both setup steps already reach the host's `capture` (phase 4: `fgos init` in-process,
`npm run build:skills` through `runHostRoute`), so relabelling right after capture inside the host covers both, and no
Node file changes in this phase.

## Inputs

- Phase 2's label door and label prompt (ACE crate functions behind `fgos internal context-engine label`,
  `--prompt <tool>/<unit>`). Call them in-process, never by spawning the route.
- Phase 4's capture in `apps/fgos/src/wiring/outside_text.rs`, which answers which units are pending.
- The decide door: `decide_purpose` in `apps/fgos/src/wiring/dispatch_decide.rs` (`pub(crate)`), the function behind
  `fgos dispatch decide --for <purpose>`. Call it in-process for purpose `review`.
- The run door: `fgos run "<prompt>" --provider <executorId> --capability review --json` (AGENTS.md "Run Door
  Contract"; `apps/fgos/src/wiring/run.rs`). Start it as a child of the same binary (`std::env::current_exe()`,
  argv elements, never a shell string), because `fgos run` owns its cancel handlers and settles and records the Unit
  for its own process lifetime. Read the label from `data.results[-1].runResult.agentClaim.summary`.

## Files it may write

`apps/fgos/src/wiring/outside_text.rs` (only the `mod relabel;` line and the one call after capture),
`apps/fgos/src/wiring/outside_text/**`, `apps/fgos/tests/outside_relabel.rs`.

Phase 4 created `outside_text.rs` one wave earlier. Phase 7 runs in the same wave, only reads that file and writes
other files, so the two phases share no written file.

## Steps

1. **Port and policy** (`outside_text/relabel.rs`): a `Labeler` port with one method, given a unit's label prompt,
   answering label JSON or a reason. `relabel_pending(pending, labeler, label_door)` runs the pending units of this
   capture one after another. It writes each parsed label through ACE's label door. A refused or unparsable label
   leaves the unit pending and is reported with the door's refusal code. An unchanged digest is never in `pending`,
   so it is never re-run (A2).
2. **Host adapter**: ask `decide_purpose("review")` once. On `out-of-process`, the adapter `Labeler` runs one
   read-only `fgos run` per pending unit (no `--writes`) with the door's prompt, each with the run door's own timeout.
   On any other answer, no labeler runs. Capture prints one line per pending unit:
   `outside unit <tool>/<unit> awaits a label: fgos internal context-engine label --prompt <tool>/<unit>`, which an
   agent session uses to label inline.
3. **Answer**: capture's answer gains `relabelled`, `stillPending` (with reasons) and `labeller` (`run:<executorId>` or
   `none:<mechanism>`). Setup succeeds when labelling fails, because pending units load as skill lines (D6).
4. **Tests.**
   - Policy, in the module's own `#[cfg(test)]` block with a test `Labeler` standing in for the port (the port is the
     boundary; no env switch, no test-only branch in the policy): every pending unit is asked once, a good label is
     written, a bad label stays pending with its reason, and an empty pending list asks nothing.
   - Wiring, in `apps/fgos/tests/outside_relabel.rs`: in a fixture project where nothing serves `review`, capture of
     a changed unit prints the await line, writes no label and still succeeds. The `out-of-process` adapter is
     proven by phase 8's live run (A2) where the project serves `review` out of process; otherwise it is reported as
     not exercised.

## Verify

`cargo test -p fgos --bin fgos outside_text::relabel` and `cargo test -p fgos --test outside_relabel` green, and
`node --test test/architecture.test.mjs` green (no new `.mjs`). Pass: all green.

## Rollback

Revert the phase merge. Pending units keep loading as skill lines.
