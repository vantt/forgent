# Closing report: a confined lead runs the pre-land checks itself

The change is on main: `15fb8d3bf2`, landed 2026-12-25 13:36 (Asia/Saigon). A lead can now run
`fgos coding verify --base <ref> --worktree <path>` through its run supervisor and gets a ticket and an evidence file,
with no owner question. It takes effect once a release carrying this commit is activated and the head is rotated.

## Acceptance criteria

Evidence for 1 to 3 is the closing gate, ticket `c-51487-1798172880642`, run on `a384f13296` (the landed branch tip). Its
Rust check exited 0, which includes the tests named here.

| criterion | evidence |
|---|---|
| 1. ticket outside the cage, no question | `a_lead_gets_a_ticket_at_once_and_the_verbs_own_answer_settles_it` in `packages/run-supervisor/rust/tests/head_ticket_verb.rs` |
| 2. evidence file, checks and result named | `domains/coding/rust/tests/test_verbs.rs` reads the evidence at `evidencePath`; the test of criterion 1 covers the ticket's `result` |
| 3. refusals | `every_refusal_writes_no_ticket_and_asks_the_owner_nothing`; `the_shipped_coding_pack_gives_a_lead_a_ticketed_verify_and_denies_every_other_head` |
| 4. spec records the grant | `docs/platform/run-supervisor/spec.md`, decision history entry of 2026-12-23 |
| 5. live proof | not proven yet, see the follow-up below |

## Follow-up: live proof of criterion 5

One item. On the activated release, one lead run records verify evidence. Owner: `supervisor`. Due: 24 hours after the
release that carries `15fb8d3bf2` is activated. The secretary is asked to open the row.

## Closing gate

`noNewRed: true`, `green: false`. Rust, authority and format checks passed. One Node test was red and labelled inherited:
`live self-check: every repository platform doc passes every doc-health rule`. Three platform doc lines named
`docs/distillery/sources/`, which main's `51610648af` removed. Main has since repaired it: the same test passes on
`15fb8d3bf2`, so no trunk-red row is needed.

## What was weaker than planned

- The red-team seat gave no verdict on the first two refresh merges (its provider account had reached its usage limit on
  the first). Each had one independent review instead of two. The last two merges had one independent review each, PASS
  with no findings.
- `verify.regenerate.run` was not run on the final merge `a384f13296`. The reviewer judged that it would change no
  tracked file. The one-door scan could not run in the lead's cage for that merge; the gate's Node and Rust checks ran on
  the host.
- Two refresh merges were committed by the owner by hand, because the runner could not: `4bd15e540d` (known defect
  `p-u6zqkzhrtu`, since closed) and `a384f13296` (`git-wal-corrupt` on a 710-path merge, matched to `p-jratddrj7p` by
  its size, not proven). Both were compared with both parents and matched the expected content.
- One more refresh was refused because of a skip-worktree file (`p-e3arjew7jh`).

## Left over

- Row `p-oqnuz7ivaj` (a timed-out gate leaves its tests running) also covers verify. The secretary is asked to name it.
- The case `wf-run-1798170963632-aef3f587` and the older `wf-run-1798087399800-a0963777` are still open. A lead may not
  close them; the keeper closes the cases of a `done` plan.
- Worktree and branch `261223-2330-lead-verify-ticket/plan` are clean and merged; the keeper removes them.
- The land kept one candidate checkout: `land-4187483-1798180570498326938-1`, `land-cleanup-deferred: operation-id-conflict`.
- Source row `p-mody4fx3wq` closes from this plan's `done` status.
