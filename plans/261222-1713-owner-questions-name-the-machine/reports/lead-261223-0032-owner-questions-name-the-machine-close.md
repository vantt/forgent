# Closing report: owner questions name the machine

fg-server2, 2026-12-23 00:32 (+07). The plan is on main as `9b97e7c38b` (land ticket `c-6630-1797960586959`). The land is
one commit at the end of the last wave. It takes effect for the owner with the next activated release.

The closing gate `c-1796-1797959089859` ran at d806a0d4c5: green, `noNewRed: true`, 20 minutes. Outside `plans/`, the
landed tree is identical to the tree the gate checked.

## Criteria

| # | Evidence | Result |
|---|---|---|
| 1, 2 | `questions_verb` and the in-file tests of `wiring/questions.rs`, in the gate's Rust run | met |
| 3 | `store_usecases` in the same run, with the texts of the four cited questions | met |
| 4 | `question-event-payloads.v1.json` has no diff between the base 1f08a52a0a and the landed commit | met |
| 5 | `head_request` and `backlog_checkpoint` tests in the same run | met |
| 6 | Web tests 22 of 22 at 9029c68b05 (earlier session of this lead); the web directory is unchanged since | met |
| 7 | `core/skills/_shared/owner-communication.md` line 99 states the `asked on` rule | met |
| 8 | The closing gate above | met |

## What was proven less directly

- The new test in `questions_verb.rs` skips itself only when PID 1 is the fgOS gate, and the release check runs outside
  that gate. That it ran is concluded from the code; the gate's result does not list single tests.
- Phase 3 step 2 asked for one question of each program-written kind through the built binary. That was not done: a head
  session is refused `request-socket-unavailable`. Instead the texts were checked against the real rule in a scratch
  copy (earlier session), and `questions_verb` drives the rule through the built binary with its own question.
- `fgos coding verify --base main` was not run: a lead's request for it goes to the owner. The gate covers its authority,
  format and test checks; the citation check ran separately with no new finding; the branch changes no plan file, so the
  plan-contract check had nothing to read.

## Found on the way

- The first land (`c-4207-1797960303234`) was refused `main-checkout-dirty-overlap` on a file of plan 261222-1831 that this
  branch never touched. Backlog row `p-zud52bjkug` holds the cause as read from the code; no test reproduces it yet.
- The land's answer carries `retainedNote: land-cleanup-deferred: operation-id-conflict` for
  `land-3133920-1797960605192439819-1`. The land itself is complete.

## Left for the supervisor

- Merged branches to delete: `owner-questions-name-the-machine/p01` and `/p02`. Their content is on main.
- Three workflow cases are still open: `wf-run-1797935391711-f869389a`, `wf-run-1797935394072-561f2566` and
  `wf-run-1797938308001-b596d6d0`. A lead cannot close them.
- The retained land operation above.

No debt and no live-proof follow-up.
