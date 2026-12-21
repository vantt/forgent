# Closing report: host-aware-claims (phases 05-08)

Phases 01-04 were already on main (d01ea3ff99). Phases 05, 06, 07 landed as their own commits on main; phase 08 is this
report. The plan itself is not set `done` here (the supervisor does that).

## Proof per acceptance criterion

| # | Mark | Proof | Where |
|---|------|-------|-------|
| 1 | core | Signed claim commit with `{holder, host, handle, epoch, base, at, nonce, sig}`; one door; one refusal text builder; release on `done`/`withdrawn` | phase 01: `a_signed_claim_ref_carries_handle_and_epoch_and_a_forged_or_legacy_ref_is_judged_on_read`, `a_plan_that_goes_done_or_withdrawn_releases_the_claim_this_machine_holds_whoever_writes_it` in `apps/fgos/tests/backlog_door.rs`; `apps/fgos/tests/head_session.rs` |
| 2 | core | `claim-lost` on land, `claim --advance/--release`; branch untouched | phase 03: `a_claim_taken_over_on_origin_refuses_advance_and_release_as_claim_lost_and_a_status_fact_carries_the_epoch` in `backlog_door.rs`; land wiring tests |
| 3 | core | Epoch on item events; stale-epoch events held out of the fold and listed in `backlog show` | phase 03, `packages/work-item/rust/tests/` |
| 4 | core | Presence ref on origin from `watcher-tick` and `mailbox-sync`; `unknown` is never `stale`; observer-clock staleness with skewed clocks; doctor row | `a_machine_whose_presence_never_existed_is_unknown_never_stale` in `packages/identity/rust/tests/presence.rs`; `presence_refs_round_trip_through_origin_between_two_machines_and_a_retirement_replaces_one`, `the_staleness_threshold_is_the_config_key_and_a_retired_machine_judges_retired_at_once` in `backlog_door.rs`; `every_tick_publishes_presence_even_one_that_does_nothing_else` in `packages/supervision/rust/tests/watcher.rs`; doctor row `identity-claims-presence` (unit test in `apps/fgos/src/wiring/doctor/identity.rs`) |
| 5 | core | Takeover after T (config `supervisor.claimTakeoverAfterSec`, default 1800, min 300), epoch bump, one owner line; unknown never taken; handoff; retire makes claims takeable at once | `a_stale_or_retired_holders_unpinned_claim_is_taken_over_and_the_owner_is_told_once`, `a_holder_that_never_published_a_presence_is_never_taken_over_and_the_owner_hears_of_it_once`, `a_fresh_holder_a_claim_of_this_machine_and_a_lost_race_take_nothing_and_raise_nothing` in `watcher.rs`; `a_stale_or_retired_holders_unpinned_claim_is_taken_over_one_epoch_higher_and_the_old_holder_is_fenced`, `two_machines_taking_over_one_stale_claim_end_with_one_holder`, `a_handoff_gives_the_claim_to_the_named_machine_one_epoch_higher_and_only_the_holder_may_make_it` in `backlog_door.rs` |
| 6 | core | `ownerMachine` at raise; effective owner is the claim's current host (takeover moves it); queue/done count own events only; `handled` refuses other machines' (`event-other-machine`); successor skips another machine's asker | `packages/supervision/rust/tests/queue.rs`: `two_machines_events_share_one_stream_and_each_machine_sees_waits_for_and_closes_only_its_own`, `one_id_raised_on_two_machines_is_one_event_owned_by_one_of_them`, `a_plan_event_follows_the_claims_host_so_a_takeover_moves_it_to_the_taker`; `tests/wake.rs`: `an_answered_question_of_another_machines_asker_has_no_successor_here`. Partly debt, see below |
| 7 | debt-ok | Specs and plan contract updated, one changelog fragment per behaviour (5 fragments), decision narratives in the owning specs' decision history | phase 07, commit 8d396e8b43; `check-decision-citation-drift` has no new findings |
| 8 | core | Pin is a hard constraint, set/clear for row and plan; pinned machine only; a silent pinned machine is never taken over and raises one event | `a_pin_and_a_preference_are_set_and_cleared_on_a_row_and_a_plan_and_a_pin_refuses_a_claim_elsewhere`, `a_pinned_item_is_never_taken_over_even_from_a_silent_holder`, `a_handoff_of_a_pinned_item_goes_only_to_its_pin` in `backlog_door.rs`; `a_pinned_claim_of_a_silent_machine_is_never_taken_and_raises_one_owner_event_per_episode` in `watcher.rs`. Record-only for the frontmatter render (owner decision A of 2026-12-21; render follow-up row exists) |
| 9 | core | Hint is soft: a hinted claim is left to a fresh preferred machine and taken when that machine is not fresh; a hint never refuses | `a_claim_hinted_to_a_fresh_other_machine_is_left_to_it_and_taken_when_that_machine_is_not_fresh` in `watcher.rs`. The hint is judged on freshness only, not on a free lead slot (see decisions) |
| 10 | core, live-proof: supervisor | Not provable before an activated release on two machines | follow-up row **p-6xmkj55ktp** (area `supervision`, owner supervisor); live run recorded later in `reports/live-proof.md` |

## Named debt

1. **Legacy coordination events (criterion 6, part).** An event raised before `ownerMachine` existed has no owner field,
   and the Event Store envelope does not expose the mirror-ref machine, so the rule "owned by the mirror machine" cannot
   be applied. Such events stay owned by every machine that reads them, as before. They drain as they are handled.
   Row **p-vxagmxx6aa** (area `event-store`).
2. **Pin and hint render** into admission order and the frontmatter is not done (record-only by owner decision A of
   2026-12-21); its follow-up row already exists.
3. **Phases 01-04 have no phase artifact set `done`** in the record (the earlier agent never set them). Not touched.

## Live-proof follow-up (one named row)

Criterion 10, owner supervisor: row **p-6xmkj55ktp**. The row sits as a pending file written by `fgos backlog add`; it
reaches main with the next `fgos backlog checkpoint`.

## Presence push cost

`heartbeat_if_due` (`apps/fgos/src/wiring/presence.rs`) pushes at most once per `max(timer interval, T/6)` per machine,
the last publish being remembered in `<state>/identity/presence-published`, which both timers share. At the default
T = 1800 s the gap is 300 s or the timer's interval if longer, so **at most 12 pushes per hour per machine**, however
short the tick (the watcher calls it every tick, `mailbox sync` calls it with interval 0). Each push is one
fast-forward push of a commit of about 200 bytes to the machine's own ref (no contention with other machines). This is
derived from the code and the throttle, not measured on a live pair; the live run of criterion 10 should read it off
origin's reflog.

## Gate result

* `fgos coding verify --base origin/main` ran once on the committed tree at 4959bbe92e: plan-contract, authority, fmt and
  citations green; tests red on 4 cargo targets, none caused by this plan (below). Evidence file:
  `.fgos/runtime/coding/verify/4959bbe92ef5222bb1cee6332fdf04e8a71c7682/8d396e8b43060de9dafd1618b7d0244a7df7d960-98312270c0e3.json`
  in the main checkout.
* `fgos release check --worktree <path>` and `fgos land` of a plan branch are the lead's host steps and were **not**
  run: this work landed phase by phase as fast-forward pushes to main under the standing night brief, each after its
  own affected tests, `cargo fmt --check`, census and authority regeneration.

## Trunk red seen (not this plan's)

| Check | What | Why not ours |
|-------|------|--------------|
| `fgos-agent-start-context --test all` `goldens::every_head_opening_golden_is_composed_byte_for_byte` (planner-task) | the opening now says `fgos land --paths "plans/<dir>/**"` while the golden has the old text | commit cc9dc9ca3e (planner skill lands plan dirs), not touched by this plan |
| `fgos-config --test all` `registry_defaults::every_doc_line_in_a_bundled_standard_file_is_the_render_of_its_schema_node` (`watcher.questionDefaultAfterMinutes`) | doc line of the 120 to 480 change not re-rendered | commit aeae81e691, not touched by this plan; my key `supervisor.claimTakeoverAfterSec` is not named in the failure |
| `fgos-git --lib` `invocation_root::tests::*` (2) | fail in the full run, pass alone | load flake |
| `fgos --test all` `mailbox_routes::*` (7) | unix socket path too long under the long `TMPDIR` | pass (63 of 63) with a short `TMPDIR=/tmp/h2` |
| `fgos-git --lib` `wal::tests::ten_thousand_terminal_operations_...` | very slow (over 60 s) under load | passed |

Node tests in the worktree: `test/docs`, `test/skills`, `test/distribution`, `test/scripts` fail here for lack of an
installed node toolchain in the worktree (addon not built), unrelated to the change; `doctor-registry.test.mjs` passed
in phase 05.

## Decisions and caveats for the owner

* A take-over's reason is returned in the door answer and in the watcher's event, not stored on the claim fact (the
  claim-set event has no reason field).
* A takeover by hint considers freshness only, not a free lead slot on the preferred machine.
* A handoff made before the receiver's record syncs can make the receiver read `claim-lost` conservatively until it reads
  the claim-set event.
