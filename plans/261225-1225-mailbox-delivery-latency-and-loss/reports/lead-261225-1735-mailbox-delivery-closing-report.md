# Closing report: mailbox delivery latency and loss

Plan branch `mailbox-delivery-latency-and-loss/plan`, tip `dbaf11ed6c`, holding main `93a5e3600a`.
Landed on main as `1c598cf863` on 2026-12-25 19:41 (+07).
Gate on this tip: green, `noNewRed` true (c-3673-1798199034699). `fgos coding verify` on this tip: red in its test step, see below.

The gate was green with `noNewRed` true on the earlier tip `41cd5bb088` (c-12922-1798194642331). Main then changed
`apps/fgos/tests/supervision_verbs.rs`, which this branch also changes, so the branch was brought up to main and is checked again.

## Evidence per criterion

| # | Result | Evidence |
|---|---|---|
| 1, 2 | met | `69862bac93`; `mailbox_sync_child` runs the argv read from `scheduler.yaml`, seen red first |
| 3, 4 | met | `d93c02a3e5`, `fcbfb172f5`, `10fa3bf3b3`; `mailbox_routes`, refusal tests seen red first |
| 5 | met | `c061c49912`; store status test seen red first |
| 6 | met | `3cec2a0a91`; result kept in the history, carried by the event, logged by the keeper job |
| 7 | met for the mechanism, see below | `06a0dd5a84`; both tests seen red first |
| 8 | met | closing gate c-3673-1798199034699 on `dbaf11ed6c`: green, `noNewRed` true |
| 9 | follow-up | row `p-wsdjjp4vyw`, owner supervisor, 24 h after the release that carries this plan is active on both machines (due instant on the row: 2026-12-27T13:00Z, to be moved if the release is activated later) |
| 10 | met | `c4fdd0207e`, `bc67b8d4a7`; the old line is gone from code, tests and spec |

Tests on the earlier merged tree `41cd5bb088`, run by the unit in its sandbox: `fgos-mailbox` 192 passed; `fgos --test all mailbox` 79 passed;
`fgos --bin fgos mailbox` 40 passed; `fgos-session-host typed_wake` 10 passed; `supervision_verbs` 85 passed, 1 failed
(`max_discoveries_starts_the_first_in_pull_order_...`, `request-socket-unavailable`, which also fails on the original code there).

## Cause of the 11.8 h wait

The event store holds `needs-judgement` for `head:planner-p-ieeze5slnl:idle-nudge` at 2026-12-24T16:57:22Z. The head had used its two
nudges, was raised once, and by the rule was then never nudged again. A nudge that was refused counted as a try. Now a head whose
last nudge was refused or failed is nudged again once per limit, without a second event, and new mail does not inherit old tries.
Not proven: that the two nudges of that night were refused. Their results were not kept then; they are from now on.

## Phase 2, step 1: when Claude rewrites its session file

Not timed directly. The mailbox hook registers a session only if the file already names it
(`packages/mailbox/rust/store/src/adapters/claude_head.rs`, `OtherSession`), and five sessions registered in turn on pid 26261. So the
file is rewritten on a switch, at the latest by the new session's first hook. The refusal needs that same registration, so it can
fire live. Between the switch and that hook the send works as before, which criterion 4 tests.

## Findings and dispositions

| Finding | Disposition |
|---|---|
| Recipient resolved twice in one send | accepted, fixed in `fcbfb172f5`, rechecked |
| A tab label equal to a remote handle could refuse that send | accepted, fixed in `10fa3bf3b3`, rechecked by reading |
| A test case never reached the exit it named | accepted, fixed in `06a0dd5a84`, rechecked |
| Refused nudges use up the tries; new mail inherits them | accepted, fixed in `06a0dd5a84`, rechecked |
| `receiptLatencyMs` covers only sends of the last 24 h | rejected: every count of that part has this window, and criterion 9 measures 24 h; stated in the spec |

Reviewer seats that gave no verdict (OpenAI quota, infrastructure): one of two on phases 3, 4, 5 and on the merge with main. Each of
these had one other reviewer finish.

The last merge with main (`dbaf11ed6c`) had no conflict: each side's tests in `supervision_verbs.rs` are there once, and the generators
changed no file. Its unit settled `blocked` because its two test commands could not link in the sandbox (`OrtGetApiBase`; the brief lacked
the setting), so 0 tests ran there. Verify and the gate, both outside the sandbox, are the only test evidence for this tip.

## Verify was red, and why the branch landed anyway

`fgos coding verify` (c-3539-1798199033607) passed plan contract, authority, format and citations, and failed 8 `mailbox_routes` tests
with `path must be shorter than SUN_LEN`. Verify runs under `/var/tmp/fgos-v-1000/<id>`; with the long directory name these tests make,
their Unix socket path passes the system limit. The gate ran the same selection on the same commit under `/var/tmp/r`, and all 8 passed.
This plan did not change the failing helper (its lines date from November). It was not run again on the branch point.
Raised to the supervisor for a row and an owner (event `1ef570bbf96650cb`).

## Left open

- A send by short name can still record mail for a session its process has left (a non-goal of the plan).
- Holders of a `lead:` role are never nudged when idle (a non-goal of the plan).
- Mailbox spec section 15.2 still says there is no real-time wake between machines, which the message-bus plan made stale.
- `fgos plan-branch-push` cannot be used by a confined lead: it runs in the main checkout. Recorded as friction.
- Two gate checkouts were not removed by the gate itself: `release-check-chk-c-12922-1798194642331` and
  `release-check-chk-c-3673-1798199034699` under the worktrees directory. Left for the keeper.
