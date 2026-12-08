# Phase 1 result

Finding: the commit-time syntax gate already exists on main (commits f5fc3b7cc2 and 7b17906962, plan 261208-1033
phase 7): `unit_run/syntax_check.rs::unparsable_write`, called from `commit_round` in `run.rs`, reasons
`writes-unparsable` and `writes-unchecked`, owning proof `run_loop::a_writer_round_with_an_unparsable_script_settles_a_named_refusal_and_commits_nothing`
in `tests/unit_run.rs` (also covers the parsing-file-commits case and resume). The plan's prior-art check ran before it landed.

Done here (no new code, one door): spec rule RUL86 now states the gate and both reasons; changelog fragment added.
Deviation from the phase text, kept on purpose (owner chose option A): an unrunnable or timed-out `node` is an infrastructure failure of the unit (commit `failed`, reason `writes-unchecked`, infrastructureReason `commit-failed:writes-unchecked`, retried by a resume), not a `policy-refusal`, and never a pass; `writes-unparsable` stays `policy-refusal`. Proof: `syntax_check::tests::a_script_node_cannot_check_is_unchecked_while_a_parse_failure_stays_unparsable` (gate level; the in-process PATH cannot be emptied in a round test without racing the other tests).
Verify: `cargo test -p fgos-execution-engine --test unit_run unparsable` passed (target g3-p1); full `cargo test -p fgos-execution-engine` passed.
