# Closing report: free agent slots per machine

The code of phases 1 to 8 is on main as `b43b69343e` (land ticket `c-60490-1798126374690`), from branch
`free-agent-slots-per-machine/p09c` at `ac181828c7`. It takes effect with the next activated release.

## Closing gate

Ticket `c-58925-1798122916266` on `ac181828c7`, 56 minutes: `noNewRed: true`. Rust, authority and format checks pass. The
Node check is red on two tests that are also red at the branch point:

| Test | Cause seen |
|---|---|
| `CLI run against the real repo root, with the checked-in baseline, exits 0` | 10 uncited ids in two rows on main, `p-dwkqrwng6e` and `p-feeimsknln`; this plan touches neither |
| `E3 census creates its own repositories and ignores caller repository paths` | a child process timed out; it passed when rerun |

The one Rust test that was red in the gate before (`two_adds_of_one_idea_at_once_...`, row `p-ln6kvsltgm`) and the four
others of the first gate are green here. The discovery cap test, which no sandbox could run, passes.

## Acceptance criteria

The tests named per criterion in `phase-09-integration.md` were each found passing in this gate's log.

| # | Result | Evidence |
|---|---|---|
| 1 to 5 | met | `lanes.rs`, `machine_level.rs`, `supervision_verbs.rs` |
| 6 | met | `presence.rs`, `portfolio.rs`, `watcher.rs`; `rg running_there packages/supervision` finds nothing on the landed branch |
| 7 | met | `test_run.rs`, `confinement_policy.rs`, `supervision_verbs.rs` |
| 8 | met | `phase-08-parallel-test-runs.md`: `CARGO_SLOTS` stays 3 |
| 9 | met | `machine_level.rs` and the job's wiring test |
| 10 | live proof, owner supervisor | the follow-up below |
| 11 | met | `backlog_door.rs` |

No named debt.

## Follow-up: live proof of criterion 10

Owner: supervisor. Due 24 hours after the release that carries this plan is activated. Three things to see:

1. `fgos slots --json` shows a level that changed at least once from real disk pressure.
2. A claim hinted to a machine that publishes 0 free leads was taken by the other machine (`fgos backlog show`). This is
   also the live half of row `p-ylxxt3ehx3`.
3. A confined worker's test run appears in `<stateRoot>/capacity/runs.jsonl`.

Activate the release on fg-server and fg-server2 close together: a machine still on the old release publishes no free
number, and the new readers pass over it.

## What differs from the usual path

- Phase 9 took four cases and 31 writing runs across the plan (approved 33), 59 of 100 runs. Each Rust land on main
  conflicted with the generated mutation census (row `p-mvzxcjqlj2`), which cost a merge and a full gate each time. Main
  has since deleted that file.
- One writing run was lost to a low disk the lead had not checked, and one to the runner, which refuses to commit the
  deletion of a conflicted file (`policy-pre-existing-dirt-vanished`, recorded as friction). Deleting the file in one run
  and merging in the next avoids it.
- The merge runs are recorded as failed although their reviewers passed them: the configured `cargo test --workspace`
  is red inside the sandbox. The gate on the host is the test proof.

## Left over, not deleted

- `...-p09` and `...-p09b`: superseded; each holds an unfinished merge whose content is on main through `p09c`.
- `...-plan`: 843 staged paths that no session of this lead made. Its branch holds none of the landed code. Someone must
  read them before it is removed.
- `release-check-chk-c-58925-1798122916266`: the gate's own checkout; its removal timed out.
