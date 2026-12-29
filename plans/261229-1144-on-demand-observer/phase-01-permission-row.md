# Phase 1: The permission row and the proofs of the clock

Capability: `code:implement`. Decisions: D2, D6, D7, D14, D18. Criteria 2, 3, 5.

## Inputs

- The discussion §3 (points 1, 6, 10, 22) and §4; `plan.md`, "Facts found while planning".
- The `coach` row of `packages/session-host/contracts/head-permissions.v1.json` and its two tests in
  `packages/session-host/rust/tests/permissions.rs` (search `the_coach_settles` and `only_the_coachs_cage`).

## Files

The footprint of row 1 of the phase table. No Rust source outside tests changes; if one seems needed, stop and say why.

## Steps

1. Add persona `observer` after `coach`: `inherits: head`, `writes: ["plans/reports"]`, `mailbox: false`,
   `peers: false`, `transcripts: true`. Rows:

   | prefix | decision | other fields |
   |---|---|---|
   | `session read` | allow | `read: true`, `targetAt: 2`, `limits: {"--lines": 1000}`, as the supervisor's |
   | `ticket` | allow | `policy: node`, as the planner's: its own land tickets |
   | `land` | allow | `policy: node`, `refuseFlags` as the coach's |
   | `session type` | deny | |
   | `session write` | deny | it could carry a status change (`plan.md`, Facts) |
   | `mailbox send` | deny | |
   | `backlog set`, `backlog import`, `backlog claim` | deny | |

   `friction show` stays closed: D6 opens screens and transcripts only.
2. Tests in `permissions.rs`: one new case for the observer (each row above, the cage, `backlog add`, `backlog link`, `friction record` and
   `mailbox inbox` still allowed, `can_i` refusing `land --branch`). It also asks the table for every `fgos` command that phase 2 steps 2 and 3 name; none may
   answer `ask` or `deny`. `mailbox: false` is asserted. Change `only_the_coachs_cage...` to say that exactly the coach and the
   observer read transcripts, each with drafts under its own name. Add `observer` to the persona lists that name every persona
   (cage entries exist, `session hold`, no `session finish`, no board log).
3. `packages/mailbox/rust/core/tests/wake.rs`: a sender with no head, a new key each time, sends 60 wakes 900 s apart, each delivered
   before the next; all take effect. Its title says that the lifetime cap does not apply to it. It is the owning proof of the exemption.
4. Add `ended` with prefix `head:observer-` to `core/watcher/definitions/session-gone.query.json` and
   `core/attention/definitions/head-gone.query.json`; add the role to the table of
   `an_ended_head_raises_session_gone_and_head_gone_like_a_gone_one_unless_it_is_a_lead`.
5. `docs/platform/session-host/spec.md`: a paragraph on the observer persona beside the coach's; the two places that say "coach only" or "the one
   persona" about transcripts now name both. `docs/platform/agent-confinement/spec.md` §9.9: the grant also serves `observer`
   (owner answer A on `q-sateqsc5jb`), title and "Ai được" included. In both, no other rule changes.

## Verification

`cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos-mailbox-core`, `cargo test -p fgos-supervision --test all definitions`,
then `fgos coding test run --base <branch point>`. Pass: all green, and `git diff --stat <branch point> -- 'packages/*/rust/src' apps` is empty.

## Rollback

Revert the phase's commits; nothing outside the branch changed.
