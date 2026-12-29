# Prove the whole resume and land

Capability: `code:implement`. Acceptance criteria 5 and 6 in [plan.md](plan.md). Runs on the plan branch with phases 1 and 2 merged.

## Inputs

- `plan.md`; the merged diffs of phases 1 and 2.
- `packages/execution/engine/src/unit_run/run.rs`: `bind_seat`, `bind_in_queue`, `answer_wrong_briefs`.
- `packages/execution/engine/tests/unit_run.rs`: `a_wrong_brief_stops_the_unit_and_only_an_answered_resume_goes_on`; the fixture's `bind`
  drops the session and its port answers a canned recheck.

## Files it may write

The footprint of phase 3 in `plan.md`.

## Steps

1. To the detail of a `seat-continuity-unavailable` refusal add, where the engine takes the binding, what removes the cause and `fgos run --resume <id>`,
   or, in a playbook case, that the step has ended and a new case is needed.
2. Test the whole path with the real bind: a writing unit driven without herdr, a checker blocked by a wrong brief, a resume with herdr
   present and an answer, a second producer round that commits. No test-only branch in source.
3. In the host's wiring tests join the engine to the real `CasePort` once: blocked, answered, committed, settled in the case.
4. Test the refusal: the kept model is gone at the resume, the detail names it and the command; with the model back the same resume without an answer goes on.
5. Write the changelog fragment (`- Fixed:`).
6. Run the pre-land verify and land.

## Verify

```bash
cargo test -p fgos-execution-engine --test unit_run
cargo test -p fgos run_unit
fgos coding test run --base <branch point>
fgos coding verify --base main --worktree <path>
```

Pass: all green. A reviewer names, for each new test, the line whose removal turns it red.

## Rollback

Revert the phase's commits.
