# Closing report: no waiting on people

Lead: head:lead-forgent-261208-1813-no-wai-29c80, fg-server2. Closed 2026-12-09 on the supervisor's order (10:42 local): close now rather than wait for an rc and a review carrying
the review-answer fix. What that leaves unproved live is named debt below.

## Releases

One rc served both milestones (decision in `lead-261209-0240-land-and-rc-request.md`): v0.2.0-rc.18,
`sha256:73f281a43104f085c3d445c00ae0296eae5b70e41fd1ee10e8237fd87fd39354`, built from main 52b4fb726b and active
since 2026-12-08T20:22:03Z. The review-answer fix (c4d83fe3ee, landed in this plan's closing land) is in no rc yet; the supervisor builds the next rc from
main after this plan.

## Code on main

Plan code landed as cc554ff5e9 (ticket c-46119-1796755759329; full gate c-37789-1796748913025 green on 05afda4fbc).

| Commit | What |
|---|---|
| f5dbe43fa6 | the keeper starts the next planner from the newest standing order |
| df09e1085a | session read shows only its own pane's screen across two live panes |
| 05fcadef64 | an urgent plan never reaches a busy lead; the urgent definition named |
| bb451b4cb7 | a shaper answers its own discussion's question; a refused door raises an incident |
| effb169ac7 | the review unit delivers findings through the watcher; read verbs run without an append lock |
| 05afda4fbc | review fixes: shaper ownership, incident dedup after a successful raise, undeliverable finding settles the review, same-pass planner cap, three keeper-claim proofs |
| c4d83fe3ee | the watcher reads a pretty-printed `fgos run --json` answer; landed in this plan's closing land (gate c-133580-1796784637075 green; the separate land c-136473-1796787587665 failed `land-regenerate-failed`) |

## Criteria

| # | Mark | Evidence | State |
|---|---|---|---|
| 1 | core | `packages/supervision/rust/tests/standing_order_source.rs` (start, cap, planned, live planner, no step, held claim, other machine, restart, same-pass cap); wiring in `apps/fgos/tests/supervision_verbs.rs` | met by tests |
| 2 | core | `reports/shaper-refusals.md` | met |
| 3 | core | `packages/run-supervisor/rust/tests/head_request.rs`, `apps/fgos/tests/questions_head.rs`; live: q-hkvfdhyoik (`live-m1.md` b) | met |
| 4 | core | `apps/fgos/tests/supervision_verbs.rs` two-pane test; live read of two leads on rc.18 (`live-m1.md` c) | met; the writer that mixed panes was never found (debt below) |
| 5 | core | `packages/supervision/rust/tests/watcher.rs`, `packages/event-store/rust/tests/`; live: review unit-run-1796782059147-7e7e7dc5 read `supervisor plans` and `supervisor queue` under confinement (`live-m2.md`) | read met live; delivery failed live on the host log parser, fixed in c4d83fe3ee with an owning test; live delivery is debt |
| 6 | core | `packages/supervision/rust/tests/wake.rs` | met |
| 7 | debt-ok | `reports/urgent-definition.md` | met; a wider urgent definition than P0 is debt |
| 8 | core | first half: `live-m1.md` (a) shows no live planner start, idle reason `at-cap`; second half: `live-m2.md` | not met live: closed as debt on the supervisor's order; owner question q-5d5j4p3mjs stays open (default A, test proof plus debt) |
| 9 | core | c-37789-1796748913025 green on 05afda4fbc; c-133580-1796784637075 green on c4d83fe3ee | met |
| 10 | core | rows below | in the closing land |

## Rows

| Row | Fixing commits | Closing land |
|---|---|---|
| p-x27xexadzk | f5dbe43fa6, 05afda4fbc | closes; the live planner start is debt |
| p-u45wrvmnre | 05fcadef64 | closes; the wider urgent definition is debt (criterion 7) |
| p-a6uqmeqbvs | bb451b4cb7, 05afda4fbc | closes; live q-hkvfdhyoik |
| p-6ock5utzfd | bb451b4cb7, 05afda4fbc | closes |
| p-k264v7n6an | effb169ac7, 05afda4fbc, c4d83fe3ee | closes; live delivery on an rc carrying c4d83fe3ee is debt |
| p-jeiiqpugwc | df09e1085a | stays open as named debt: the mixed-pane writer is unfound (see the handoff report) |

## Named debt

- Criterion 7: an urgent item wider than plan priority P0 (for example a `coordination-chore`).
- Criterion 8, first half (owner question q-5d5j4p3mjs open; if the owner answers B, it reopens as a row): a live planner start from the standing order. It needs a tick with
  lead load under two and a newest order whose next step names a settled discussion, a ready row or a draft plan.
  An `Idle` verdict writes no event, so the idle reason has no live trace.
- p-jeiiqpugwc: the writer that mixed another seat's output into a lead's pane is unfound.
- Review findings deferred at land: 6 (rotation race gives a stale-low unsealed age; the read-only proof covers the
  store layer, not the verbs), 7 (the confined plans and queue test proves routing, not a read-only mount),
  8 (weak dedup of repeat incidents and of findings across reviews).
- Under finding 2's fix, a finding that could not be delivered is dropped after the problem is recorded, not raised
  again by a later tick.
- The probe exposed two shaper frictions: `questions ask` from a discussion worktree refuses that worktree's `.fgos`,
  and `--ref` takes the discussion slug, not its minted id.
- Criterion 8, second half: a review on an rc carrying c4d83fe3ee whose findings appear on `fgos supervisor queue`.
  Check: the first hourly review after the next activation. The five findings of unit-run-1796782059147-7e7e7dc5
  were dropped (listed in `live-m2.md`); the supervisor decides whether to raise them by hand.
- Review route executor failures: row p-hiuuaescu3.
- Rows for the secretary to open: the unbounded `fgos events export` killed after 40 s, and its help missing
  `--stream` and `--since` (review finding 5, hit by this lead too).

## Left for cleanup

- Branch `discussion/ds-y7ux45gnzk-no-waiting-probe` at 3ae6cfcb70 (unlanded probe log; the discussion stays
  `paused`; a discussion has no withdrawn status).
- Worktree and branch `no-waiting-on-people/p09-review-answer` (delivered by the closing land; the land door removes the worktree).
- Branch `origin/no-waiting-on-people` (tip 23e66c6f6b, delivered to main in cc554ff5e9).
