# Closing report: plan 261125-2137 (the work item record)

The plan closes by the owner's chat decision of 2026-12-14 09:58 (relayed by the supervisor): criterion 6 is recorded as named debt and the speed work leaves this plan. Every other `[core]` criterion has its proof on main (`reports/integration.md`); criteria 9 and 10 are met, criterion 17 is named debt as planned.

## Named debt

1. **Criterion 6, query speed (`[core]`, debt by owner decision 2026-12-14 09:58).**
   - Measure: median of 10 warm runs of `fgos backlog query <ready|order|what-if <id>|stale-blocked> --json`, end to end, CLI start included, on the activated release; at most 100 ms each. The 100 ms text is unchanged.
   - Now: 106 to 114 ms on release 293fa5dac01b (`reports/query-bench.md`, last section).
   - Cause: the in-process read and fold of the store's events (an 11 MB `events.jsonl` plus 4 MB shards, about 15 MB per run, about 10k `mprotect` calls), a bwrap probe per process (about 9 ms) and the bwrap wrapper around each of the 4 remaining Git children (`for-each-ref`, two `cat-file`, `ls-tree`, all started in `packages/event-store/rust/src/read.rs` `read_from`).
   - Owner: the owner, possibly through a council discussion.
   - Carried work: branch `domain-agnostic-item-component/p18` (`7b3867e8ba`, worktree `forgent-worktrees/261125-2137-domain-agnostic-item-component-p18`) is not landed. It removes a second fold from `backlog show` and adds the host-level test `a_read_verb_folds_the_stream_once_so_show_starts_no_more_git_children_than_query`. A review found nothing blocking but the test was never run (the worker sandbox cannot link the fgos crate) and may depend on checkpoint warm-up; it neither cuts nor pins the `query` child count. The follow-up decides whether to land, rework or drop it. Phase 18's footprint was widened to `packages/event-store/rust/src/**` and `packages/event-store/rust/tests/**` under criterion 6 for that work. Phase 18 is parked on this row.
2. **Criterion 17, main traffic (`[debt-ok]`).** Measure `git log origin/main --first-parent --since=2026-12-14 --name-only`, each commit classed by its paths as ds-aj3jnoasai §3 row 19, into `reports/main-traffic-week.md`; target below 10% `plans/`-only commits; earliest date 2026-12-21.

The secretary is asked to open both backlog rows (raised as coordination-help on `plan:261125-2137-domain-agnostic-item-component`).

## Closing gate

`fgos release check --worktree <p16 worktree>` at main `99b1530094`: running at land time (ticket c-21672-1797216947383); result recorded with the phase 16 close.

## Cleanup

- Unlanded, kept: `domain-agnostic-item-component/p18` and its worktree (carried by debt row 1); nobody deletes it.
- The phase 16 worktree carries only this plan's reports and lands through the branch land.

## Open owner questions touching this plan

- q-mfgdgdechh: 44 untriaged old Work items left as open backlog rows (blocks nothing; default A).
- q-2us2bty5ce (supervisor's): the release edit on main; release is the supervisor's.
