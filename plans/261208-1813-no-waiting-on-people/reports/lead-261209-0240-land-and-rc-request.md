# Lead report: code landed, one rc requested

Lead: head:lead-forgent-261208-1813-no-wai-29c80, on fg-server2, 2026-12-08 23:03 to 2026-12-09 02:40.

## Outcome

The code of phases 1, 2, 3, 4, 6, 7 and 8 (built on fg-server, branch `origin/no-waiting-on-people` tip 23e66c6f6b) is on
main as `cc554ff5e9` (land ticket c-46119-1796755759329). Phases 5 and 9 remain: the rc and the live proofs. Phase 5 is
parked on lead:SUPERVISOR for the rc.

## What ran

| Step | Ticket / commit | Result |
|---|---|---|
| Widen out-of-footprint paths of phases 1, 3, 7 (criteria 1, 3, 5) | c-5257, c-5001, c-5264 | pending widens, written into plan.md by the land |
| Merge main into `no-waiting-on-people/p05` (unit, gemini) | 6b00065c76 | clean; both parents kept |
| Review of `git diff main...HEAD` (reviewer subagent) | - | nothing blocking; 8 findings, dispositions below |
| Fix findings 1-5 (two units; the first lacked the pending-widen path `usecase.rs` and blocked) | 05afda4fbc | pass; owning tests added |
| Full gate `fgos release check` on 05afda4fbc | c-37789-1796748913025 | green: `npm test`, `cargo test --workspace`, `authority check` |
| Regenerate and commit the census before land (workaround of p-emk3d4batf) | a01e780428 | only the census differed |
| Land | c-46119-1796755759329, main cc554ff5e9 | done after three environmental failures (below) |

## Review dispositions

| # | Finding | Disposition | Where |
|---|---|---|---|
| 1 | Shaper answer ownership rested only on the checked-out branch | accepted, fixed: the asker must also hold the calling `head:` role | `usecase.rs` `same_head_role`; test `a_shaper_on_another_discussions_branch_is_refused_for_a_question_another_role_asked` |
| 2 | Undeliverable review finding retried every tick forever | accepted, fixed: the review settles, the problem is recorded and the next review can start | `watcher.rs`; test `an_undeliverable_finding_settles_the_review_blocked_and_lets_the_next_review_start` |
| 3 | Incident dedup key inserted before the raise (a failed raise was silent) | accepted, fixed: key inserted only after a successful raise | `head_request.rs`; test `a_failed_incident_raise_for_a_refused_shaper_is_retried_until_it_succeeds` |
| 4 | Standing-order cap blind to planners started earlier in the same tick | accepted, fixed | `supervision.rs`, `standing_order_source.rs`; test `a_planner_started_earlier_in_the_same_keeper_pass_counts_toward_the_cap` |
| 5 | Missing held-claimed, held-other-machine and restart proofs | accepted, three tests added | `tests/standing_order_source.rs` |
| 6 | Rotation race gives a stale-low unsealed age; read-only proof covers the store layer, not the verbs | deferred: a stale-low reading, not torn data | named debt for `closing.md` |
| 7 | Confined plans/queue test proves the routing only, not a read-only mount | deferred: the write failure is tolerated in code | named debt for `closing.md` |
| 8 | Repeat-incident and cross-review finding dedup is weak | deferred: already in the handoff's debt | named debt for `closing.md` |

On finding 2, one point for criterion 5's reading: an undelivered finding is dropped after the problem is recorded, not
raised again by a later tick.

## Land failures (environment, not the branch)

- c-39104: `wal-record-too-large`, backlog p-emk3d4batf; cleared by committing the regenerated census first.
- c-43392: `holder_lock::tests::the_borrow_vectors_row_passes_with_the_real_driver_and_real_git` (git commit exit 1 in the
  hook-background vector); passed in the full gate on the same code. No backlog row covers it yet.
- c-45505: the land cargo target was pruned during the run (`result_codes.rs` missing), the land-target twin of
  p-2iiybjxz35.
- Several `capacity-held` (`held-low-disk`) holds while disk swung between 8 and 72 GiB.

## Decision taken (inside the frame, reported)

One rc instead of rc A and rc B. The two-rc cut line existed because M2's phases rewrote files M1 wrote after M1's rc.
Here every phase landed in one land, so rc A and rc B would be the same build. The plan names this option ("drop
phase 5 and the M2 wait; nothing else changes"). Phase 5's live proofs (live-m1.md) and phase 9's (live-m2.md) both run
on that rc; no criterion changes.

## Next

lead:SUPERVISOR builds and stages the rc from main cc554ff5e9 and records its digest. The live proofs then run
(standing-order planner start, a confined probe shaper's question, `session read` of one pane, one periodic review
run), followed by `closing.md` and the closing land of the six rows.
