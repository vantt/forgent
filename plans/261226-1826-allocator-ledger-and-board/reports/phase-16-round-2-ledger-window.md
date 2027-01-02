# Phase 16 round 2: the allocation ledger is a window ledger

Steps 1 to 7 and the ledger part of the Proof section. Step 8 (closing work ends its claim) is not done.

## Size measure (step 4)
`the_state_of_a_busy_project_stays_far_under_the_snapshot_limit` (`packages/supervision/rust/tests/ledger.rs`): 100 entries
a day over 8 days (5 records each), one entry open for 60 days with 8 reports a day, three machines that start a new line
every day, so 180 counted rows. **1,397,035 bytes, 4,064 records.** Half the snapshot limit is 16 MiB.

## One change to the rule's words
"Records whose removal leaves its join unchanged" is not enough when two records say one thing: a seat that finds only
one of them old drops it, a seat with a later clock drops the other, and both are gone after a merge. The seat now names
an old record only when another says each thing it says strictly later, or alike under a greater name. The top record of
each field is then named by no seat (`seats_of_different_clocks_never_drop_both_of_two_records_that_say_one_thing`).

## Step 6
Nothing reads this ledger's events but the append adapter and the store's fold: replay and shadow read recorded snapshots.

## Proven where
Run in a confined worker: `cargo test -p fgos-supervision` 463 passed. `fgos` host tests by name: `allocator_board`,
`allocator_shadow` all pass; `allocator_two_machines` 13 of 17 (the new window-ref case among them), `allocator_holds` 4 of
5, `allocator_projects` 2 of 3, `supervision_verbs` filtered on pause, ledger, wait and hold 17 of 18.

Not proven here, to run on the host:
- four `allocator_two_machines` cases that start a confined worker: `bwrap` cannot create a namespace;
- `a_hold_that_arrives_after_an_item_was_listed_...` and `max_discoveries_...`: `supervisor wake` answers
  `request-socket-unavailable`;
- `another_project_answers_through_its_own_fgos_...`: the neighbour's `questions` read answers nothing here; cause not
  found. The test runs no command that opens the allocation ledger.

The refuting cases of the three earlier checks are covered as the plan names them; their reports were outside what this
session may read.
