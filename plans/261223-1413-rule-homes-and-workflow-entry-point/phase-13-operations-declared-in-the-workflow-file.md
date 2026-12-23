# Phase 13: The workflow file declares what an operation writes and proves

Capability: code:implement

Runs after phase 3. Phases 13 to 17 run before phase 4; their numbers are last only because phase 1 was already recorded as done when it was added.

## Inputs

- Decision D9 and the owner's answer to `q-cnuynahl7t` (2026-12-23): D9 is kept in full.
- `packages/execution/rust/src/declared_stamp.rs`: four lists of coding operation names.
- `normalize_activities` in `packages/workflow/rust/src/definition/guide.rs`; `guard_entry` in `admission/rules.rs`;
  `activity_result_kind`, `evidence_gaps_of` and `pinned_plan` in `admission/port.rs`; `evidence_gaps` in
  `packages/execution/rust/src/run_result/evidence.rs`.

What the code does today (read 2026-12-23 on main):

- **The write right already comes from the workflow file.** `guard_entry` refuses writes to an activity whose `effects` is not
  `writes`, and reads nothing from the name lists.
- **The proof shape is the one live use of the names.** `activity_result_kind` maps the operation name to `gate-verdict` or
  `review-verdict` through `result_kind_of`. A renamed or new operation loses its check without a word.
- **The other lists serve a path nobody was found to start.** `mutation`, `evidence` and `onAdvance` by name are read only by
  `declared_operation_fields` (the `declared` option of a unit run) and by a fallback for an assignment with no `mutation`. No code
  outside the tests was found that sets that option. The one product caller of `build_assignment` passes an inline contract.
- The lists already disagree with the files: `compound-learn` is `effects: writes` in `retro.yaml` and read-only in Rust.
- `propose/mod.rs` names the activity `review-item` in three places.
- A case reads its guide from its own start event, and a start loads the definition from the main checkout or the release, never
  from the worktree a unit writes in, unless a person names it with `--dir`. So a worker cannot widen its own activity by editing the file on its branch.

## Files it may write

The footprint of phase 13 in `plan.md`.

## Steps

1. Prove first that nothing starts a unit run with `declared`: the callers of `run_unit` in `apps/fgos/src`, the CLI, a units
   file, a stored playbook. Write the search in the commit body. If one is found, stop and return `blocked` with it.
2. `guide.rs`: an activity that names an operation declares `proof`: one of the kinds the code can check, or `none`. `operation: none`
   (`integrate`, `remove-delivered`) names no operation: it needs no `proof` and has no role. A missing or
   unknown value is refused at load, and the message names the activity, the key and the accepted values. The list of
   kinds is exported by `evidence.rs`, next to the checks; there is no second list.
3. `guide.rs`: an activity with `effects: writes` whose operation has a read-only role (`READ_ONLY_ROLES`) is refused at load.
   The role is the one of the operation in `steps`; an `<step>/<operation>` that `steps` does not hold is refused at load too, so a
   mistyped name cannot skip the rule. No key of a workflow file lowers what the code demands of a run that writes.
4. `port.rs`: read the kind from the activity's `proof`. A case opened before this change has no such key in its stored guide: read
   it by the two old names in one function, with one test and a comment that says when it can go. The load rule of step 2
   keeps every new case away from it.
5. `propose`: the review activity is the one of the guide with `proof: review-verdict`, not the id `review-item`. None or more
   than one answers with today's refusals `guide-activity-missing` and `guide-activity-ambiguous`.
6. Add `proof` to every activity with an operation in `domains/coding/workflows/*.yaml`: `gate-verdict` for `validate-plan`,
   `review-verdict` for `review-item`, `none` for the rest. Run `npm run build:domains`.
   Update the text that describes this: the `activities` row of `core/skills/fgos-workflow/references/definition-syntax.md`; RUL-WF-43 and RUL-WF-44 in
   `docs/platform/workflow/spec.md`, which name `result_kind_of`; the runner spec where it describes the stamp, and RUL94 in
   `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`. Re-record the vectors in `packages/workflow/contracts/` whose guides
   name an operation without `proof`.
7. Delete the four name lists, `result_kind_of`, and the `declared` path of a unit run (the option, `pinInputs`, which
   needs it, their record fields, the option count and `run-unit.v1.json`, the host method, the Node export `stampDeclaredAssignment`, the branch in `build_assignment` and the expected outputs written there by
   name), with the tests that prove only that path. Keep the inline stamp and `READ_ONLY_ROLES`. An assignment without
   `mutation` is refused by name instead of guessed. The commit names each retired test and why.
8. Tests in `packages/workflow/rust/tests/`, on sample workflows with operation ids that no Rust file knows: a new read-only
   operation under a writing role runs read-only; a new operation with an existing proof kind is refused at settle without that
   shape; a missing `proof`, an unknown one, and a writing activity with a read-only role are each refused at load.

## Verify

`cargo test -p fgos-workflow -p fgos-execution -p fgos-execution-engine`, `cargo test -p fgos --bin fgos unit_run_host`,
`cargo test -p fgos --test all workflow_verbs`, `node --test test/architecture.test.mjs test/setup/packaged-definitions.test.mjs`,
then `fgos coding test run --base <commit before this phase>`. Green except rendered copies.
`git grep -nE '"(lock-decisions|judge-ambiguity|scout-blast-radius|compound-learn|shape-plan|resolve-question|scoped-subtask|fix-verify-red)"' -- 'packages/*/src/*.rs' 'packages/*/rust/src/*.rs' 'apps/fgos/src/*.rs'`
finds nothing outside test modules; `validate-plan` and `review-item` remain only in the old-case reader of step 4.

## Rollback

Revert the phase commit. A case opened with the new key still loads in the old code, which ignores an unknown key of a stored
guide and reads the name.
