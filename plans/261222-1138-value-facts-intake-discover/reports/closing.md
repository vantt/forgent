# Closing evidence: value facts are written by the stage that knows them

Code on main: `d846bde21f` (phases 1 to 5, 2026-12-23 07:58) and `f550e5d586` (phases 7 and 8, 13:53), both by `fgos land`.

## Criteria

| # | Evidence | State |
|---|---|---|
| 1 | `apps/fgos/tests/backlog_door.rs`: `an_add_with_a_value_block_records_the_facts_with_the_row_and_a_refused_fact_records_nothing`; contract and manifest compared by `backlog_door_schema.rs` | met |
| 2 | `apps/fgos/tests/choose_verb.rs`: `a_row_kind_is_asked_with_its_own_options_and_no_others_passed`, `the_row_kinds_offer_exactly_the_value_sets_of_the_work_item_model`; `packages/choice/rust/tests/kinds.rs`: `options-missing` instead of `malformed`. `row-effort` and `row-risk` have no caller for now (D10) | met |
| 3 | `git grep value-facts-mapping -- core domains` on main names only `core/skills/_shared/value-facts.md`; clarifying, discovering and exploring cite it | met |
| 4 | `fgos-coding-discovering` SKILL.md and `judge-ambiguity.md` state the footprint question, the verdict rule and that the dispatcher records (D10) | met |
| 5 | `fgos-clarifying` opens the row with one `backlog add` and the value block; `test/skills/fgos-clarifying.test.mjs` | met |
| 6 | [backfill.md](backfill.md) | met: both shares rose, no refusal |
| 7 | `backlog_classify.rs` and `value_classify.rs` are gone; `the_retired_backlog_classify_verb_is_refused_as_an_unknown_subcommand`; census and vectors regenerated | met, with one deviation from the letter, below |
| 8 | Work-state and choice specs, decision history D1 to D10; `changelog.d/261222-1138-value-facts-intake-discover.md` | met |
| 9 (debt-ok) | [backfill.md](backfill.md) | not shown as met: tier about 64% of the listed open rows; named debt below |
| 10 (live proof, secretary) | One follow-up, below | later |

Criterion 7, the letter: the search finds one line outside plans, history and archive, the name of the refusal test itself in `choose_verb.rs`. It spells the retired verb on purpose. `CHANGELOG.md` also names the verb in prose, as release history.

## Gates

| Gate | Tip | Answer |
|---|---|---|
| c-597039-1797985748767 | 971d075485, phases 1 to 5 | green, `noNewRed: true` |
| c-655746-1798003976027 | 125a11633e, phases 7 and 8 | `noNewRed: false`: one red test |

The second gate was red only on `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`, and that test was green in the branch-point rerun, so the gate labels it introduced. The lead judged it the flaky test of row p-ln6kvsltgm: it failed with `lock-busy waited_ms=10000`, the symptom that row records on main since 2026-12-16, the disk was under heavy load, and the branch does not change the add path. **The owner decided in chat at 13:53 to land on that evidence, for this land only.** A second gate (c-665983-1798008588733) ran no test, because the land had removed its worktree. So the test is not proven green on this tip; the next release check is its proof.

`fgos coding verify`, which the domain doctrine asks for before a land, was not run: the lead does not hold it. Its parts ran one by one: plan check, citation drift and document health in the branch, authority, format and tests in the gate.

## Order

The plan puts phase 7 after the end of phase 6. The owner chose in chat at 13:34 to land phases 7 and 8 while the backfill still ran; the secretary had saved the full list of rows first.

## Found and fixed on the way

`fgos choose` with several `--kind` flags answered only the last one, while the shared fragment asks four in one call. Fixed in phase 7 with a test (125a11633e). It settles point 2 of row p-a74h65szgd; phase 3 settled point 1; point 3 stays open there.

## Follow-ups

- **Criterion 10, live proof.** Owner: secretary. Due 24 hours after the release that carries `f550e5d586` is activated: the first real intake opens a row with mission and tier, and the first discover run on a real row leads to effort and risk with evidence.
- **Criterion 9, named debt.** The model was unsure of the tier of 204 open rows, and of the mission of 29, out of 572 listed. Tier stands at about 64% against the 80% asked. These rows need a judgment by a person or a session that reads them, not a second run of the same question. The secretary is asked to open the row.
- Flaky or trunk red met by this plan, owned elsewhere: p-ln6kvsltgm, p-jad2fnogoq; and the `fgos:dev` case of `help-routes.test.mjs`, red in the release checks of 10:25 and 11:09.

## Left over

- Worktrees and branches `p02` (8e2ba5e799) and `p05` (30ac9a5c1a): their work is on main through the squashed land, but their tips are not ancestors of main, so `fgos worktree remove` refuses them. `p05` holds about 17 GiB of Cargo output. The owner agreed to delete that output; no head can write there (q-qqa6cexjsf).
- The workflow cases of the eight phases and the merge case stay open: the lead cannot write their records.
- `apps/fgos/Cargo.toml` was widened under criterion 6 by mistake; it belongs to criterion 7.
- The plan branch was never pushed to origin while it ran: `fgos plan-branch-push` refuses in this setup.
