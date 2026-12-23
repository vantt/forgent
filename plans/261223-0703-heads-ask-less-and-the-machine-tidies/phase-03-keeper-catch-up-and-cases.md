# Phase 3: The keeper catches up, closes cases, and says what it left

Capability: code:implement

## Inputs

- `plan.md`: criteria 3, 4 and 5, section "Keeper".
- `apps/fgos/src/wiring/supervision.rs`: `tend_on_keep`, `tend_disk`, `run_sweep_steps`, `keep_json`.
- `apps/fgos/src/wiring/supervision/cleanup.rs`: `worktree_findings`, `branch_findings`, `held_names`, `is_held`.
- `apps/fgos/src/wiring/workflow.rs`: `close_case`. `apps/fgos/src/wiring/session_write_publish.rs`: `catch_up_main_within`.
- `packages/supervision/rust/src/keep.rs`: `clean_up`, `Report`.
- Phase 2, merged.

## Steps

1. Put the new steps in a new file `apps/fgos/src/wiring/supervision/tidy.rs`, as rows of the list `run_sweep_steps` runs.
   They own no Git call and no ledger write.
2. `catch-up`, first: call phase 2's `catch_up_if_behind` for the main checkout, with no wait for the slot, through one new
   entry in `session_write_publish.rs` that shares the ports of `catch_up_main_within` but
   names no target, so it only ever moves the trunk and refuses when main is on another branch. Busy is not a failure; the
   next run tries again. Any other refusal is the step's failure, with its code.
3. `cases`: for each open case, take the plan directories its bindings name (`<plan dir>-plan`, `<plan dir>-pNN`, matched
   exactly against the portfolio). Close it through `close_case` with the reason `plan done` only when it has at least one
   binding, every binding names a plan of the portfolio, and each of those plans is `done` in the record and holds no claim.
   A binding that matches no plan keeps the case open: a closed case cannot be reopened. A case closed meanwhile is success. A refused close
   (`close-refused`, a live hold) is kept and recorded, not a failure.
4. Ask `is_held` on the delivered worktree and merged branch findings too, so a held claim or an unfinished plan protects
   them. The finding must come back once the plan is done.
5. Record what was left alone: `keep::Report` gains `kept`, a list of subject and refusal code, filled by `clean_up` and by
   the `cases` step. `keeper run` prints it, and each run replaces `.fgos/runtime/keeper/cleanup-kept.json` with it, so the
   file is the present state and does not grow. It raises no event and mails nobody.
6. Tests. In `keeper.rs`: a refused removal is in `kept` with its code and the event stays open. In
   `supervision_verbs.rs`: a run with origin ahead moves main, and a second run changes nothing; the case of a done plan is
   closed once, and those of a running plan, of a claimed plan, with no binding, and with one binding that names no plan stay open; extend the existing delivered
   worktree test with a dirty one, which is kept and named, and one of a running plan, which is not offered.
7. The guard for the two tests that fail in a cage at `supervisor wake` comes with the branch of phase 5; keep it.
8. Update the "Disk sweep" and "Cleanup above the floor" paragraphs of the supervision spec, and add one decision entry.

## What the code asks for

- `tend_disk` and `tend_on_keep` return nothing and run before `keep::run` makes the `Report`: hand the `kept` entries of the
  `cases` step over to it. A run that is skipped because the keeper is busy does not touch `cleanup-kept.json`.
- `close_case` is private. It answers `case-closed` (success here), `close-refused` and, on a live hold,
  `case-advance-busy`: the last two are kept and recorded. Any other code is the step's failure.
- `portfolio::plan_on_record` falls back to the `lead:` line of `plan.md`, so read a claim from the record's holder, for the
  plan and its phases, never from `Plan::lead`.
- `run_worktree_words` and `clean_up` drop the refusal code today; `kept` needs it.
- `held_names` keeps the dated directory name, but a plan's branches are `<slug>/plan` and `<slug>/pNN` without the date, so
  `is_held` misses them. Match a branch by its slug before the slash, exactly, and test it with a dated plan directory.

## Verify

`cargo test -p fgos-supervision` and `cargo test -p fgos --test supervision_verbs` pass. Several of these tests skip themselves inside a head's cage: read the output, and run them where they do not
skip. Then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit. A case already closed stays closed.
