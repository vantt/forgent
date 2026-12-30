# Closing report: a shaper does its whole job alone, and one router reads what the owner wants

Landed once on main as `e8c8b220d4` (branch commit `602a7e5383`, tree `ade1c4eb6b`) on 2026-12-30 at 13:20. The pre-land verify of exactly that commit answered `passed: true` (ticket `c-13344-1798609060273`). It leaves 23 heavy Node test files to the release's full run; that verify did not run them.

## Criteria

The tests named here ran and passed in that verify.

| # | Evidence |
|---|---|
| 1 [core] | `a_shaper_on_a_row_splits_its_discussion_into_three_by_one_land_and_the_keeper_opens_a_child_after_its_ceiling` |
| 2 [core] | `two_lands_from_a_head_on_a_row_take_its_claimed_discussion_and_never_another_that_names_the_row`, `a_new_directory_another_clone_published_before_the_lands_fetch_is_not_landed_over`, `a_discussion_branch_lands_what_the_main_checkouts_workflow_allows_and_the_target_does_not_hold` |
| 3 [core] | `a_shaper_opens_on_a_row_and_only_a_caller_that_speaks_for_the_owner_records_discuss`, `a_shapers_row_claim_keeps_discovery_off_it_until_the_discussion_that_shaper_claimed_is_paused` |
| 4 [core] | `only_a_person_or_the_secretary_writes_an_intent_and_a_refused_call_writes_nothing`, `the_keeper_records_that_a_row_the_owner_wants_discussed_needs_a_shaper_and_no_discovery` |
| 5 [core] | the test files the criterion names, `head_session.rs` and `supervision_verbs.rs`, green with the entries on the router |
| 6 [core] | `who_needs_the_owner_is_read_from_the_workflows_and_any_doubt_about_them_refuses_every_head`, and the land test named last under 2. The code of the two laws compares no persona name; `session finish` still names planner and shaper, which is neither law |
| 7 [core] | `who_needs_the_owner_is_read_from_the_workflows_and_any_doubt_about_them_refuses_every_head`, `a_shaper_settles_a_discussion_only_after_an_approve_asked_by_its_topic_or_directory` |
| 8 [core] | `a_shapers_branch_holds_a_discussion_that_only_just_reached_origin_and_lands_without_add_add`, `a_save_merges_the_trunk_only_when_both_changed_a_path_and_touches_no_other_checkout`, and the crash tests beside it |
| 9 [debt-ok] | met: the projection tests are green in that verify, and `git grep -n split-list -- core domains docs/knowledge` finds nothing |

## Accepted limits

- A person's `paused` or `settled` during a live land gives the claim back, and a SIGKILL of the land runner alone uncovers its land. No text is lost: the land refuses a moved target.
- A split's new directories are not claimed by the parent, so that their own shaper can claim them.
- The lookup of an open discussion falls back to the default domain, and the keeper reads only the coding route table (`p-hbzdqxn2uk`).

## Rows opened on the way

- `p-4e4zcx2wvw`: a claim asked by a discussion's short address does not see one held under its directory address (older than this plan).
- `p-hbzdqxn2uk`: the keeper routes every row through the coding table (older than this plan).
- `p-klgyks5wpt`: the land crash matrix is flaky under load.
- `p-uk36cxipt4`: a staged host can carry stale contract files.

## Follow-up

- `p-txbuzvydis`: the live look on the activated release, owner `supervisor`. Tests cannot show whether discover now sends too much to the owner.
- Release: ordered by the owner for right after this land, and requested from the supervisor (event `609f7e1ed1e2c606`). Not activated when this report was written.
- Leftover worktrees (`check3` to `check11`, `close`, `plan`, `p04`, `p05`, `p09`) are the keeper's.

## Lesson

The code was built by the evening of 2026-12-29 and landed about 18 hours later. Part of that was real defects: eleven tests of this plan were red in the first full verify and were fixed. The rest was the checking itself: a build directory shared between checkouts tested the wrong libraries, a replaced rule expired overnight and turned trunk red, and git hid a changed generated file. Make the worktree right before its verify and use it for one verify only.
