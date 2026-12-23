# Phase 7: how the lead settled the validation findings

Validation unit-run-1797988360652-d1b2f6e9. The producer said READY WITH CONSTRAINTS, the reviewer NOT READY in both rounds. Settled before the implementation run:

| Finding | Settled as |
|---|---|
| Retiring the old tests leaves no proof of `--fact-source decide`, which stays | Accepted. The test `value_facts_are_set_with_evidence_shown_and_corrected_by_a_later_set` in apps/fgos/tests/backlog_door.rs is extended: a `backlog set` with `--fact-source decide` stores that source and a later set corrects it. |
| The verify line would call the activated release, which keeps the verb | Accepted. The refusal is proven by a test on the working-tree host, not by plain `fgos`. |
| Each retired test must name its owner | Accepted. The two producer reports list the owners one by one; the implementation report repeats that list. |
| backlog_door_schema.rs has a classify branch | Accepted. It is removed with the contract entry. |
| CHANGELOG.md still names the verb | It is release history and stays. It is an allowed exception to criterion 7. |
| docs/platform/work-state/spec.md is in the phase file's list but not in the plan table's cell | Phase 7 edits the two mentions; the file is in the plan's footprint. Phase 8 rewrites the section. |
| No impact-analysis posture is recorded | The probe answered in-process for the reviewer and unavailable for a sandboxed producer earlier today. Posture taken as degraded: every reference was found by text search and the compiler proves the deletion. |

## After the implementation run (unit-run-1797989016015-d7fd9aac, commits bf61766a59 and 318337fded)

| Finding | Settled as |
|---|---|
| The `invoke` line of `backlog` in command-manifest.json still offers classify | Accepted, a real leftover. Fixed in the phase 8 writing run; the file is in the plan's footprint. |
| The refusal test sits in choose_verb.rs, not with the parser's flag refusals | Kept: it replaces, in the same file, the test that proved the verb was served by the host. |
| 10 failures in the `all` target were not compared with the branch point | They name the worker's environment. The closing gate on the merged branch compares them; no land happens before it. |

## The late fix of `choose --kind` (unit-run-1798001993090-f13a09b2, commit 125a11633e)

The secretary met it while running the backfill: `fgos choose` with two `--kind` flags answered only the last one (row p-a74h65szgd, point 2). The shared fragment tells intake to ask four kinds in one call, so it was fixed inside this plan.

| Finding | Settled as |
|---|---|
| Reviewer and red-team, both rounds: no defect | Nothing to do. |
| `cargo test --workspace` not proven green by the worker; `activation_lock_multiprocess` failed once and passed 7 of 7 alone; 9 unit tests of the `fgos` binary failed in the worker's sandbox | Judged by the closing gate, which runs outside that sandbox and compares with the branch point. |
| help-routes, the `fgos:dev` door case, failed for the worker | Same. The case is also red in the release checks of 10:25 and 11:09, which do not carry this commit. |
| The merge with main conflicted in `apps/fgos/tests/backlog_door.rs` | Main had adapted a test of the retired verb; the branch keeps it deleted. The census was regenerated. |

## The last writing run of phase 8 (unit-run-1797998942437-8640ae64, commit 8539ec8586)

One finding, by both seats: the worker's result did not list the regenerated census file. A form fault of that result; the change itself is in scope and correct.

## Order of the land

The plan says phase 7 waits for the end of the backfill. On 2026-12-23 13:34 the owner chose in chat to land as soon as the gate passes, for this one land, while the backfill goes on: it runs on the installed release and on a saved list of rows, not on main. Condition set by the lead: the secretary confirms the list is saved.

Closing gate c-655746-1798003976027 on tip 125a11633e: Node, authority and format pass; Rust has one red test, `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`, green in the branch-point rerun, so `noNewRed` was false. The lead judged it the flaky test of row p-ln6kvsltgm (lock-busy after 10000 ms, disk under heavy load, add path not changed by the branch) and asked. The owner decided in chat, 2026-12-23 13:53, to land on that evidence, for this land only. Landed as f550e5d586.
