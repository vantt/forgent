# Live proofs, milestone 1 (rc A = rc.18)

Release: v0.2.0-rc.18, `sha256:73f281a43104f085c3d445c00ae0296eae5b70e41fd1ee10e8237fd87fd39354`, from main
52b4fb726b, active on fg-server2 since 2026-12-08T20:22:03Z (activation `act_000001a257520615`, event
1fba69cc36daf92f).

## (b) A confined shaper records an owner question (criterion 8, first half): PASS

- Discussion: `ds-y7ux45gnzk`, a throwaway probe directory, landed at main b544624dd1.
- Head: `head:shaper-ds-y7ux45gnzk` (handle claude-tjiz@fg-server2, persona shaper), started by the supervisor with
  `fgos session start shaper --name ds-y7ux45gnzk` (run dir `.fgos/assignments/head-shaper-ds-y7ux45gnzk-2/runs/01`).
- Question: **q-hkvfdhyoik**, asked 2026-12-08T20:34:08.653Z, ref `discussion:no-waiting-probe#Q1` on branch
  `discussion/ds-y7ux45gnzk-no-waiting-probe`. `fgos questions show q-hkvfdhyoik` shows asker
  `head:shaper-ds-y7ux45gnzk`, persona `shaper`, state `cancelled` (cancelled by the same head at
  2026-12-08T20:34:16.967Z, reason "Probe done").
- Refusals on the way (reported by the supervisor, mail cfbe859e478e8f18), both worth a row of their own and neither
  a refusal of the write itself:
  1. `fgos questions ask` run from the discussion worktree refused that worktree's own `.fgos` copy; it worked with
     `--dir /home/vantt/projects/forgent`.
  2. `--ref ds-y7ux45gnzk` and `--ref discussion:ds-y7ux45gnzk#Q1` were refused `ref-invalid`;
     `discussion:no-waiting-probe#Q1` (the directory slug) was accepted. The ref grammar keys a discussion by slug,
     not by its minted id.
- The shaper saved its round log on branch `discussion/ds-y7ux45gnzk-no-waiting-probe` at 3ae6cfcb70, which is not
  landed. That branch is left for cleanup; the probe discussion stays `paused` (a discussion has no withdrawn
  status; the land door accepts only open, paused and settled).

## (c) `fgos session read <lead role>` shows only that lead's pane (criterion 4, live): PASS

The supervisor read `head:lead-forgent-261208-1813-no-wai-29c80` (claude-mkpb@fg-server2) and
`head:lead-forgent-261205-1709-stabil-d28ef` (claude-lti6@fg-server2) on rc.18. Each read showed only that head's own
conversation (supervisor mail 890ee5b80ee2b6f2).

## (a) The standing order opens the next planner on a plan close or a freed lane (criterion 8, first half): no planner; idle reason `at-cap`, with no event to show it

Triggers since rc.18 activation: plan 261208-1033 done on main at 2c9a355890 (2026-12-09T01:29:44Z; its lead ended at
02:09:28Z, event b2700756016f4445); plan 261205-1709 done at ba98ffe526 (`plan-done` event 171efdad42639639 at
02:20:01Z; its lead ended at 02:31:13Z, event d63550996fcf51bd); and three `lane-freed` events (94d0f01d3f27a376
02:11:55Z, 0ecb4557f2d899fa 02:16:55Z, b86527d7d639ec46 02:20:02Z). Every `supervision.keeper-*` event of the
project stream (`fgos events export --stream project`, read up to 02:43:16Z) from activation on:

| Event | ts (Z) | Type | Item | Reason |
|---|---|---|---|---|
| 5f30c86e35109c61 | 2026-12-08T20:26:12 | keeper-wake | secretary | actor-live, owner-input:q-yl6l24fj24 |
| e0373cd16e3b0cfb | 2026-12-09T01:33:20 | keeper-wake | secretary | actor-live, owner-input:q-ab6gzewnf4 |
| f275a952412a773f | 2026-12-09T01:34:45 | keeper-wake | 261205-1709-stabilize-install-and-other-projects | actor-live, step lead |
| 71de283adf8e282a | 2026-12-09T01:34:52 | keeper-wake | secretary | actor-live, owner-input:q-busfw564ue |
| 05f3f123632494f5 | 2026-12-09T02:13:49 | keeper-wake | secretary | actor-live, owner-input:q-xi7sw4babg |
| d4c5891a85a5921f | 2026-12-09T02:14:55 | keeper-wake | secretary | actor-live, owner-input:q-5d5j4p3mjs |

No `keeper-start` of a planner and no `keeper-hold` or `keeper-raise` for the standing order. The reason, read from
`StandingOrders::verdict` (`packages/supervision/rust/src/standing_order_source.rs`) against the live state:

1. **At cap, before and after both closes.** The cap is `min(supervisor.maxLeads = 2, PLAN_CAP = 2)`, checked against
   lead load plus live planners before the step is read. At 1033's close four leads were live (the periodic review at
   02:07Z read `leadsLive: 4` from `fgos supervisor plans --json`). After 1709's lead ended (02:31Z) two plans still
   run with live leads, this one and 261208-1813-release-land, which is still the cap. The verdict is `Idle(AtCap)`.
   An idle verdict produces no record, so it writes no event: the "says why" is shown only by the owning tests of
   criterion 1 (`packages/supervision/rust/tests/standing_order_source.rs`, the at-cap and no-step cases).
2. **Below the cap it would hold, not start.** The newest order on main is still `## 2026-12-07 10:40` (last changed
   c2c6677bf8). Step 1's six rows are all named by plan 261207-1726's `source`, so step 1 is planned; step 2 names no
   row, discussion or plan, so the verdict would be `Hold` (one needs-judgement raise), never a planner start.

So a live planner start cannot be observed while this plan runs: its own lead is half the cap. The owner decision on
accepting the test proof and naming the live start as debt is q-5d5j4p3mjs (recommended and default A, after 24 h).
