# Phase 3: Integration, acked-read evidence and close

Rows: p-hzs2roh4y3 (closed on existing evidence); close of the plan. Capability: `code:test`.

## Inputs

- `plan.md` of this plan: the acceptance criteria and the evidence table.
- The plan branch, with phases 1 and 2 merged.
- `domains/coding/rust/src/host.rs` (`state_of` and its unit test) and `domains/coding/rust/tests/plan_check.rs`
  (`a_beyond_the_rule_row_names_an_answered_question_and_fails_closed_when_the_store_cannot_be_read`).

## Files it may write

- `plans/261219-2357-owner-questions-fewer-right-place-never-stuck/reports/` (the closing report only)

## Steps

1. On the plan branch, run `cargo test -p fgos-coding host::tests` and
   `cargo test -p fgos-coding --test plan_check a_beyond_the_rule_row`. Both pass. They are p-hzs2roh4y3's owning
   proof: the read goes through `fgos questions show`, an acked question with an answer counts as answered, and a
   failed read is reported. The Node file the row names was removed in 9b9bd75fe5.
2. Run `fgos coding test run --base <branch point>` on the combined tree.
3. Run the closing gate: `fgos release check --worktree <plan worktree>`. Its `noNewRed` is the answer. A red check
   that also fails at the branch point is trunk red; raise it with
   `fgos supervisor raise --kind coordination-help --ref plan:261219-2357-owner-questions-fewer-right-place-never-stuck --reason "trunk red: <check>"`
   and go on.
4. Write the closing report in `reports/` (name from `fgos convention path`), with a `## Named debt` heading. It
   names p-3lnt76trsr and p-siwamt2owf as split out for an owner design decision, and p-nbgjswut6j as the umbrella
   kept open. All three are already in `keepOpen`. List each row this plan closes with its proof.
5. Land the plan branch with `fgos land <plan slug>/plan`.

## Verify

- Both commands in step 1 pass, `fgos coding test run` is green, and `fgos release check` reports `noNewRed`.
- Pass condition: acceptance criteria 5 and 6 of `plan.md` hold, and the closing report exists.

## Rollback

Revert the plan branch's merge commit on main.
