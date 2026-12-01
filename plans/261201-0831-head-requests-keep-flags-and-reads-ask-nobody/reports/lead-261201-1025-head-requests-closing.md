# Closing report: head requests keep flags, reads ask nobody, mailbox list shows roles

Lead: `head:lead-forgent-261201-0831-head-r-e05fe`. Date: 2026-12-01.

## Outcome

All five phases are done. The plan's code is on main at `30cda563ee`. On that tip the full gate
`fgos release check --worktree <p05>` (ticket `c-36332-1796097472760`) was green: `npm test` had 0 failures and
`cargo test --workspace` passed.

| Phase | Landed as | Notes |
|---|---|---|
| 1 Frames carry every flag | `89e53d6ff6` | Two units. A review found that the first walk covered only `run` and `session stop`. A fix unit made the walk go over every built frame and fixed `worktree create`, `metrics record`, `supervisor widen` and `supervisor done`. |
| 2 Read verbs never ask | `a3df90019c` | Verdict for each read row: `reports/phase-02-read-rows.md`. |
| 3 Mailbox list shows roles | `852880baac` | |
| 4 Specs, lead skill, changelog | `30cda563ee` | |
| 5 Integrate and gate | this report | The gate needed three runs (see Gate runs). |

## Criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | The `routing.rs` walk goes over `BUILT_FRAMES` with every flag from `command-routes.json` and `command-manifest.json`, in both the `--f x` and `--f=x` forms. Each flag is either carried or refused with detail `flag-not-forwarded:--<flag>`. Unit run: `cargo test -p fgos --bin fgos routing` 40/40. |
| 2 | core | met | `run` carries sync, plan, phase, timeout and effort. `--override` and `--account` are refused before the socket call, so no ticket is written. Tests: `routing.rs` and `node --test test/session-host/head-request.test.mjs` 96/96. |
| 3 | core | met | `session stop` carries wakeAt, plan and phase. A positive test with reason `sleep` covers it in `head-request.test.mjs`. |
| 4 | core | met | The `head-request.v1.json` args match the Node `exactKeys` lists (same tests). |
| 5 | core | met, with wire code `argv-not-allowed` | Shaper and lead `supervisor queue` are refused with detail `read-not-granted:` and no question is filed. A non-read row the caller lacks still gets `Ask`. Tests: `cargo test -p fgos-session-host --test permissions` 17 and `--test forwarder` 27. The refusal reaches the head as wire code `argv-not-allowed` with the reason in the detail. A new wire code would have meant changing the exact-code list of a contract that phase 1 owned. The specs and the lead skill state this shape. |
| 6 | core | met | `mailbox list` prints `role=<roles>`, and `--json` carries `roles`. Tests: `cargo test -p fgos-mailbox-core --test report` 18 and `cargo test -p fgos --test mailbox_routes` 62. |
| 7 | debt-ok | met | All three specs, the lead skill and the changelog fragment are updated. Running the skill build again leaves no diff. `doc-health` 12/12. |
| 8 | core | met | Release check `c-36332-1796097472760` was green on `30cda563ee`. |

## Gate runs

1. `c-28527-1796093269954`: red. Two failures, neither in a file this plan touched.
   - `a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule`
     (`packages/run-supervisor/rust/tests/head_request.rs`) passed 3 out of 3 runs alone on the same tree.
   - `ending a confined run leaves no process...` (`test/scripts/mailbox-live-confined.test.mjs`) passes in every earlier gate log on this machine.
   - Both failures are load-sensitive; the machine's load average was about 15 on 24 cores.
2. `c-33911-1796094964214`: red. Cargo was green, but `npm test` hit the gate timeout with no test failed (2,420 of about 6,460 tests had run).
3. `c-36332-1796097472760`: green.

## Executor note

`code:implement` resolves to `gemini` first. Every gemini attempt failed: agy rejects the configured model
`gemini-3.8-flash-high`, which no longer exists (it offers Gemini 4 Hydrogen); then the account `tetnu` hit its quota limit. The
fallback `deepseek` ran for about 11 minutes and stopped at its output limit without a commit. All units that
landed ran with `--provider claude`, chosen for quota reasons. This was raised to the supervisor (event
`e85d4869b256f10d`); it looks like the cause of backlog row `p-vxklimatrs`.

## Cleanup

- The land door removed the worktrees for phases 1-4.
- The phase 5 worktree `/home/vantt/projects/forgent-worktrees/261201-0831-head-requests-keep-flags-and-reads-ask-nobody-p05`
  has no commits beyond main (tip `30cda563ee`). It is handed to the supervisor for
  `fgos worktree remove --delivered-to main`.

## Ideas, not done (owner chooses)

- `packages/mailbox/rust/core/tests/frame.rs`: the placeholder list for `list.line` does not include `{{role}}`, so
  nothing stops someone from removing the placeholder later. The file is outside this plan's footprint. Benefit: one more line of test coverage.
- A dedicated wire code `read-not-granted`, instead of a detail on `argv-not-allowed`, would let a client match on
  the code. It needs one more entry in the `head-request.v1.json` code list and its test.
