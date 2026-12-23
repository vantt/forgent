# Dispositions: p-4p463ojp5j

## Cause of the lower limit (criterion 1)

The run supervisors of the heads on fg-server2 start with a soft open-files limit of 1024 and a hard limit of 524288. A release run started from a head inherits 1024, so `F_DUPFD` to 2048 is refused in its tests. The measurement is in the 2026-12-23 note of the backlog row `p-4p463ojp5j`. The lead's cage hides those processes, so the lead did not measure it again.

## Plan validation, first run (unit-run-1797990416855-41a60e9c, 2026-12-23)

The unit settled `policy-refusal` because the reviewer seat wrote `contract` as a string instead of an object (`policy-invalid-agent-result-claim`). All three seats scored the six dimensions PASS. The plan is validated again; nothing is taken from this run as acceptance.

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The producer read the impact-analysis tool as unavailable, the other seats as present | accepted | The host answers `in-process`, `tool.present`; the producer's sandbox could not probe it. Only one test function changes and nothing calls it |
| 2 | The bare verify command passes without the change when the soft limit is high, and hides a skip | accepted | `verify` in `slices.json` now runs under `ulimit -Sn 1024` with `--nocapture`; the implementer and the review need its output before and after |
| 3 | The cause clause of criterion 1 was not addressed | accepted | Named above |

## Plan validation, second run (unit-run-1797990803033-bb7fa3d5, 2026-12-23, `plan-validated` achieved)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The producer's report overstates its citations, calls the widen pending after it was rendered, and misreads the impact tool | accepted | Report wording only; the facts hold, both checkers scored the plan READY and the plan does not change |
| 2 | `verify` exits 0 on the skip path or when the name filter matches nothing | accepted | The review reads the `--nocapture` output: one test ran and no skip line |
| 3 | `cargo fmt` without a package formats the whole workspace | accepted | The implementation brief says `cargo fmt -p fgos-terminal-control` |
| 4 | `slices.json` and `dispositions.md` are untracked, so a phase worktree lacks them | accepted | They are passed as run inputs, and land with the plan directory at close |

## Implementation (unit-run-1797991300115-15bcaab3, 2026-12-23, commit 941faf8b8c)

The unit settled `findings` because its harness ran `cargo test --workspace`, which stopped at `fgos --test session_write_publish`. The reviewer seat passed both rounds and reproduced the failure on the parent code at soft limit 1024.

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | `cargo test --workspace` exits 101 in `session_write_publish` | deferred | Not reproduced: its seven cases pass one at a time. That binary is built from `apps/fgos` and holds no code of this change; the closing report names what stays unknown |
| 2 | The producer could not run the `ulimit` commands and used a probe inside the test | accepted | Both checkers and the lead ran the real limits |

## Independent review of commit 941faf8b8c (code-reviewer subagent, 2026-12-23): no blocking finding

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The raised limit stays for the whole test process, while `tests/all.rs` says its files share no process-global state | rejected | Restoring it would race the parallel tests; nothing in the crate reads the limit, and the comment in the code states this |
| 2 | The errno messages on `pipe` and `close` are more than the fix needs | rejected | The brief asked for every libc call to be asserted with its OS error |
