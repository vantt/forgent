# Phase 3: The code knows `shape`, and the context gate is gone

Capability: code:implement

## Inputs

- `packages/work-item/contracts/{work-item-vocabulary.v2,backlog-item.schema.v2,work-item-events.v1}.json`, and
  `packages/work-item/rust/src/model/{vocabulary,stage,checks}.rs`, `query/{ready,value}.rs`, `render/diff.rs`.
- `root_stages` and its two callers in `packages/workflow/rust/src/definition/validate.rs`; `past_ceiling` in `records.rs`.
- `packages/questions/contracts/questions-input.v1.json`, `rust/src/{free_text,shape,refcheck}.rs`.
- `packages/human-gate/rust/src/subject.rs`, `apps/fgos/src/wiring/human_gate.rs`, `gate check` in the command manifest.

## Files it may write

`packages/work-item/**`, `packages/questions/**`, `packages/human-gate/**`, `packages/workflow/rust/src/definition/validate.rs`,
`apps/fgos/src/wiring/{human_gate,backlog_door}.rs`, `apps/fgos/tests/cli_tests.rs`,
`packages/host-runtime/contracts/command-manifest.json`, `test/cli/fgos-manifest.test.mjs`,
`docs/platform/{work-state,questions,human-gate}/spec.md`.

## Steps

1. Measure first: count stored `stage` and `ceiling` values equal to `exploring` in the event record, the rendered backlog
   rows and the question store, read-only. Put the numbers in the commit body. On 2026-12-23 the local question cache had none.
2. In the vocabulary contract replace the root stage `exploring` with `shape` and add a map of old names, `exploring` to
   `shape`. Resolve it in one function of `vocabulary.rs`, so a stored ceiling or stage under the old name is ordered and
   compared as `shape`. New writes store the new name; a caller who writes the old name gets it stored as `shape`.
3. The workflow crate compiles the same contract in: make `root_stages` callers accept the old name through the same map, so
   a recorded definition and the still unchanged `shape.yaml` load.
4. Schemas: accept both names where a stored record is validated; offer only `shape` where a new one is written.
5. Questions: the relaxed shape applies to `discovery` and `shape`. Read `exploring` and `shaping` as before; write `shape`.
   Keep the condition that `shaping` had on a `discussion:` ref only for the old word.
6. Remove the gate `contextApprove`: the door refuses it as an unknown gate, and the help, the manifest and `--artifact` go.
   A recorded grant of kind `context` still reads, in one place, with one test. `validateApprove` keeps its name.
7. Tests, one per behaviour: an old ceiling still holds an item back; a new write stores `shape`; an old question reads; an
   old context grant reads. Extend the owning tests. Update the three specs.

## Verify

`cargo test -p fgos-work-item -p fgos-questions -p fgos-human-gate -p fgos-workflow`, `cargo test -p fgos --test all cli_tests`,
`node --test test/cli/fgos-manifest.test.mjs`, then `fgos coding test run --base <branch point>`. All green.

## Rollback

Revert the phase commit. After a release has written `shape`, set those values back first (plan.md, Risks).
