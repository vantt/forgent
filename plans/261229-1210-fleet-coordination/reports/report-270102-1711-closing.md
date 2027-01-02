# Closing report: fleet-coordination

## Verify

`fgos coding verify --base origin/main` at `17b6a18e5a`: passed. Authority, fmt, citations and clippy are green, and so
is `cargo clippy --workspace --all-targets -- -D warnings`. One test is red both here and at the branch point
(inherited): `two_clones_meet_through_window_refs_and_a_snapshot_and_no_event_ref_holds_an_allocation`. Its owner is
backlog row `p-fg4qqxz5e6`.

## Acceptance criteria

Criteria 1 to 9 and 12 are proven by the tests each one names, run by that verify (criterion 2 by its authority check).
Criterion 10: `security-review.md` carries a disposition for every finding; the accepted ones (F1, F2, F3, F5) are
applied with their proofs. Criterion 11 is a live proof and is the one follow-up: row `p-6qczc4drs7`, owner
`supervisor`, due 24 hours after the release that carries this plan is activated.

## Corrections to the plan

The host step reads `fgos coding verify --base <target>`, run inside the plan worktree: the verb takes no `--worktree`.

## Left for later

- Asking another machine to take a release (`p-j3glrh65zr`) and to change configuration (`p-qagw7ipkyh`) are not in
  this plan and need discussion.
- A command whose runner ends while the Store cannot be written keeps its record at `accepted`; the keeper's own close
  now records before it closes.
