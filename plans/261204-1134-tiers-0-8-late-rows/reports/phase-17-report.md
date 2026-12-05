# Phase 17 report: unit-run reliability fixes

Producer run; nothing staged or committed (the runner commits). Base: phase 13 landed. Scope: the three phase-16
**in** rows plus the two rows the lead moved in (output meter, output-limit mapping). Steps 3 and 5 (live units,
`fgos metrics runs`) and step 4 (route order) are **not done here**: the lead runs the live units after the code
lands. `.fgos/config.yaml` was **not edited** (it waits on phase 14's land); route order stays as it is, so claude
stays first for `code:implement` (`ce8a0f00dc`) until the long-brief unit proof exists.

## Per row: test, before and after

| Row | Fix | Owning test | Before | After |
|---|---|---|---|---|
| Started seat times out / leaves no report ends the unit before claude | An attempt whose run result fails with `execution-timeout` or `no-report` (receipt present, brief delivered, launch not failed) is flagged `endedWithoutReport`; `answer_provider_limit` walks it to the **next candidate** (no same-pool account rotation, no provider quarantine). The existing guards decide the rest: a seat that changed the worktree or HEAD stops with `partial-writes`; a pinned account stops with `account-pinned`; the launch ceiling still applies. | `unit_run.rs`: `a_started_seat_that_timed_out_or_left_no_report_is_followed_by_the_next_member` (both codes), counter-cases `a_started_seat_that_timed_out_after_writing_is_not_followed_by_another_member`, `a_started_seat_on_a_pinned_account_that_timed_out_is_not_moved_to_another_member` | the walk test and both counter-cases failed (the unit ended `execution-failure` with one dispatch and no `fallbackExhausted`) | pass |
| Pool-full refusal re-waits 900 s on the same pool | A receipt reason `start-refused:lane-pool-full` flags the attempt `poolFull`; `answer_provider_limit` returns `stop` / `fallbackExhausted` reason `lane-pool-full` at once: no retry on the same member, no other candidate launched. The attempt keeps `briefNotDelivered` so the case's dispatch is still handed back. A genuine lost brief keeps its one retry. | `unit_run.rs`: `a_seat_refused_for_a_full_lane_pool_ends_without_waiting_on_the_same_pool_again`; decision-table rows `a_full_lane_pool_stops_and_a_seat_ended_without_report_walks_to_the_next_candidate` (pool_full, ended_without_report: stop, walk without rotation, pinned, partial-writes); guard `a_lost_brief_is_still_launched_once_more_on_the_same_member` | failed (a second launch happened) | pass; guard passes before and after |
| Phase 13 quarantine recovery must hold a still-failing quota lock | **Verification only, no code change.** `login_renewed_since` lifts a quota/auth quarantine only when the login store is newer than it; a failing probe never clears a known-reset quota stop. | `accounts.rs`: the older-login countercase inside `a_new_login_clears_a_quota_limit_quarantine_in_the_read_and_the_inspection` (no separate test) | passes before and after (nothing to fix) | pass |
| Output meter counts repeated completed payloads | `supervise.rs` `is_repeated_line` (was `is_stream_delta_line`) now also excludes `message_update` `*_end`, `message_start`, `turn_end`, `agent_end`, `tool_execution_update` and a tool result's `message_end`. Counted: the assistant `message_end` and each `tool_execution_end`, once. The `*_delta` rule and the real-output cap are unchanged. | `lanes.rs`: `streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does` with the six snapshot shapes added to `pi-stream-sample.jsonl` (about 14 KB, past the 10 000-byte limit), and `completed_pi_events_with_real_content_still_count_and_stop_the_run` (a JSON assistant `message_end` and a `tool_execution_end`, 12 KB each, each stops the run). A tool result is recognised by parsing the line's `message.role`, not by a byte window | failed (`outcome: output-limit` on the snapshot lines alone); the real-output case still stops | pass |
| Output-limit stop mapped to blocked | `run_result/writer.rs` settles a failure override carrying cause `output-limit` as `resource` / `output-limit` (cause kept), so the classifier gives `infra`, not `blocked/provider-blocked`. `settle_attempt.rs` keeps its provider stop; only its comment changed. A real human prompt still maps to `blocked`. The unit loop does not walk on `output-limit`: another candidate meets the same meter. | `settlement.rs`: `an_output_limit_stop_settles_with_the_limit_named_as_its_cause` (extended with family, code, category) | failed (`provider` / `blocked`, category `blocked`) | pass; the recorded settlement vectors still match |

The live release may differ until the new bytes are staged and activated; check that before reading live counts.

## Commands run

- `cargo test -p fgos-execution-engine --test unit_run --test settlement --test accounts`: 63, 36, 21 passed.
- `cargo test -p fgos-run-supervisor`: all binaries pass (`lanes`: 16). The `internal_harness` example must be rebuilt (`cargo build -p fgos-run-supervisor --examples`) after a `supervise.rs` change, or `lanes` runs the old meter.
- `cargo test -p fgos-run-result` and `cargo test -p fgos-execution`: pass.
- `cargo fmt --all --check`: clean after `cargo fmt --all`; only my own files had diffs.

## Known failures not from this change

`cargo test -p fgos-execution-engine --no-fail-fast` also fails in three binaries this change does not touch:
`assignment_runner` (5; the stub supervisor exits 1 before binding), `confinement_cleanup` (3) and `planning` (1);
the last two are dead-process liveness checks. They run in this confined cage, and I did not run a clean-base
comparison, so "pre-existing" is **unconfirmed**. The lead should re-run them host-side.

## Notes for the lead

- No bound was changed. The 35-minute ceiling stays: the slowest successful DeepSeek attempt is 1,738 s (phase 16).
  Failover now happens at that ceiling.
- Still out, unchanged: semantic-progress or shorter idle detection, machine account inventory, brief/permission
  fixes for Claude's blocked claims, the Gemini model ladder, and `dispatch_decide.rs` wording.
- Backlog closure: no row closes here. p-atqxw6gly4 needs the long-brief live unit and the route-order decision;
  p-ufhofv22m3 needs the live units and the later per-route metrics window.
- `git diff --stat`: 10 files, all inside the write scope (engine `unit_run/{run,provider_limit}.rs`,
  `steps/settle_attempt.rs` comment, `tests/{unit_run,accounts,settlement}.rs`, `execution/rust/.../writer.rs`,
  `run-supervisor/.../supervise.rs`, `tests/lanes.rs`, `tests/fixtures/pi-stream-sample.jsonl`).

Status: DONE_WITH_CONCERNS

## Live proof on the activated release (lead, 2026-12-05)

Release `sha256:069465880f…` (activation `act_000001a244229720`, 2026-12-05 02:57Z), built from main `5a02783f2d`,
which contains `b94181da91` and `29358a48b5`. Each unit was a read-only `code:implement` unit with `--provider` naming
the route, `--plan` this plan and `--phase 17`.

| Route | Unit run | Brief | Result |
|---|---|---|---|
| claude | `unit-run-1796439909536-7f674e12` | one line (provider_limit.rs walk flags) | pass on claude, 28 s |
| glm | `unit-run-1796439915922-50bb1c9d` | one line (supervise.rs meter kinds) | pass on glm, 48 s |
| deepseek | `unit-run-1796439921225-95b2f71d` | long brief: check every in row of the phase-16 fix list against six source files | pass on deepseek, 32 m 24 s, `stoppedBy: agent`, no failover, no output-limit stop |

Gemini was not run: both of its pools are quarantined on real quota replies until 2026-12-08 (phase-16 report), and
the gemini row of the fix list stays out.

The deepseek unit's own reading agrees with this report: every in fix is present and no named guard is missing. It
adds two observations, kept as notes and not fixes: the "prior worker is closed" precondition is enforced on the launch
path (`controller/launch.rs`), not in the walk decision; and `poolFull` outranks a lease conflict (`run.rs`).

### Route order (step 4)

The long-brief unit finished on deepseek, so the order `ce8a0f00dc` set goes back as owner answer q-ndntnkx57f
option A said. A confined lead cannot write config; the exact argv is filed as owner question **q-hmffpruio3**:
`fgos config patch plans/261204-1134-tiers-0-8-late-rows/reports/phase-17-route-order.patch.yaml --reason "…"`
(the patch restores `[gemini agy-herdr-bwrap, deepseek, glm, claude]` for `code:implement`).

### Metrics (step 5)

`fgos metrics runs --since <t> --json`, by executor:

| Window | claude | deepseek | glm |
|---|---|---|---|
| since the code landed, 2026-12-04T17:15Z (old bytes were still active until 02:57Z) | 43: ok 31, blocked 12 | 7: ok 1, provider_limited 6 | 7: ok 1, exec_failed 6 |
| since activation, 2026-12-05T02:57Z | 1: ok 1 | 1: ok 1 | 1: ok 1 |

Only the second window runs the new bytes, and it holds only the three proof units. Criterion 18 (a higher ok rate per
route over a later window) needs a day of live runs and is recorded as debt in the closing report.

### Route order, revised (lead, 2026-12-05 12:55)

q-hmffpruio3 was withdrawn before any answer came. After the passing long brief, three more long briefs on
deepseek/thehive (the phase-12 units `unit-run-1796442089977-890b1fe9`, attempts 1 and 1-fb2, and
`unit-run-1796446344153-0e7469df` attempt 1) all hit the 35-minute soft deadline. So claude stays first for
`code:implement` (`ce8a0f00dc`), and p-atqxw6gly4 stays open. One of those runs also showed the lease-conflict rebind
defect, fixed in `f25bdca28e` (`phase-17-fix-a-report.md`).
