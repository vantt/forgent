# Phase 1: Skip a bare `not ok` line inside cargo output

Capability: `code:implement`

## Inputs

- `plan.md` of this directory: Approach and Acceptance criteria.
- `failing_tests` in `packages/session-host/rust/src/release.rs`, and its two tests in
  `packages/session-host/rust/tests/release.rs` (`failing_names_come_from_node_tap_and_cargo_lines_deduplicated_and_capped`,
  `a_not_ok_line_marked_todo_or_skip_is_not_a_failing_name`).
- `a_red_check_fails_the_branch_only_when_the_branch_point_does_not_have_it_too` in `domains/coding/rust/tests/verify.rs`.
- The earlier attempt, as reference only: `git diff main...fast-p-ytwruswjbk/plan`. Do not merge that branch.
- `plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md`: findings F1 to F3.

## Files this phase may write

`packages/session-host/rust/src/release.rs`, `packages/session-host/rust/tests/release.rs`,
`domains/coding/rust/tests/verify.rs`, `changelog.d/261229-1405-verify-ignores-echoed-tap-lines.md`.

## Steps

1. Write the failing test first, beside the two owning tests, with `not_ok` in its name. Write each block line as node does,
   indented (`  ---`). Cases:
   - bare `alpha` and `beta` between `running 2 tests` and `test result:` give no name, while a node failure with a
     `---` block before and after that section, and a `test x::z ... FAILED` inside it, are named;
   - two `running` lines in a row with bare echoes after each (as in ticket c-58185-1798273409543) give no name;
   - F1: node failure, `running 1 test`, node failure with block, no `test result:`: both named;
   - F3: known failure with block, `running 1 test`, new failure with block, `test result: ok.`: both named;
   - a binary that died (`running 1 test`, no result), then a node failure with block: named;
   - `running 1 test` inside the text of a node failure's block, then a node failure with block: both named;
   - a bare `not ok` with no cargo output at all: named, as today;
   - F2, the accepted limit: `running 1 test`, a node failure with block, `test result: ok.`: named. Say in the test why;
   - the other accepted limit: `running 5 tests`, `running 1 test`, `test result: ok.`, bare `alpha`: named.
2. Run it and see the bare-echo cases red.
3. Change `failing_tests`: the flag and the one-line lookahead of the plan's Approach. Keep reading line by line, the
   `# TODO`/`# SKIP` rule, the order, the deduplication and the cap. State the rule and which way it errs in the doc
   comment. Add no parameter and no second pass.
4. Extend the verify test with one case: `not ok 1 - alpha` on both sides, plus, only where `b.txt` exists,
   `running 1 test` followed by a bare `not ok 2 - beta`; expect `inherited` and passed. Keep the existing case where a
   bare `beta` outside cargo output is `introduced`. The fixture must not print `test result:`: its output reaches the
   log of the real verify that runs this test, where that line would end the enclosing section.
5. Add the changelog fragment, one `- Fixed:` bullet, after checking that no fragment on main already announces it.
6. The lead, not a worker: replay the new function over `.fgos/runtime/**/*.log` of the main checkout with a throwaway program outside the
   repository, and put the dropped names and counts in the closing report. If the
   lead cannot read the logs or build it, record criterion 4 as named debt.

## Verify

```bash
cargo test -p fgos-session-host --test release
cargo test -p fgos-coding --test verify
fgos coding test run --base 261229-1405-verify-ignores-echoed-tap-lines/plan
```

The third command may build `apps/fgos`, which a confined seat may fail to link (`p-3p4v2masrz`). Set `ORT_LIB_PATH` to
the one directory under `~/.cache/ort.pyke.io/dfbin/x86_64-unknown-linux-gnu/`. If it still cannot link, say so in the
report: the pre-land verify runs the same affected tests on the host.

Pass: all green, and with step 3 undone the new cases of steps 1 and 4 are red. A reviewer that did not write the change
is asked for one input that makes a real failure disappear.

## Rollback

Revert the phase's commit.
