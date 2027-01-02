# Close report: faster verify by better test selection

## Outcome

Every verify now reports each test with a reason, runs tests side by side, has four moments and one result
store. On the speed the plan is named for, no measurement shows that the selector makes verify faster than
main: in the noisy measurements of 2027-01-01 documentation-only and leaf-crate cases were 3 to 10 percent
slower or equal, and the script case was faster because of the new batching. The proven speed gain comes from
running Rust tests side by side (option A, 837 s with nextest against 2583 s with cargo test).

## Evidence

- Independent audit of the merge-provable criteria on 2027-01-02: 13 met, 3 partly (2, 14, 17), none unmet.
- Criterion 2 fixed after the audit (c5b1132770), reviewed PASS after two blockers were fixed, verify passed.
  Reading of "a file outside any package": with an empty result store, a file under a folder that holds crates
  but belongs to none still runs the whole workspace, which is the rule in use before (owner decision
  2027-01-01). With a recorded list it does not.
- Criterion 14 (narrowed to the nightly full run): the code records lists; the nightly job was stuck and is
  fixed (96886d7b76). No recorded nightly run since the fixes; it is part of the live-proof row.
- Lost Rust input lists after a rerun fixed (c37b6a78c3): 0 of 9 to 8 of 9 on a scratch project; not yet seen on
  this repository.
- Released and activated on fg-server2 on 2027-01-02 10:55 (+07): ba2b4d12b3. The later fixes (c5b1132770,
  96886d7b76) are on main and not yet released.

## Follow-up (live proof)

p-evunxgrfyt, owner persona: supervisor, due 2027-01-03T03:55:00Z. Criteria 9, 18, 19 and 20, the prepared
configuration (reports/config-after-activation.yaml, after fg-server confirms its release) and the first good
nightly run.

## Named debt and remainders

- p-l5ieaic5h5: criterion 17 (debt-ok). Rust tests with no recorded list that read files at run time are not
  run on every change.
- p-dbcpjqtjtm: two ways a red can be read as green (unreadable report with exit 0; composite declared-adapter
  command).
- p-7g7whxwfjc: remove the old verify forms when no branch needs them.
