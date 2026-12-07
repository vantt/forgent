# Phase 6: A planner's claim runs as a head ticket and waits for the slot

Capability: `code:implement`. Row: `p-yiowsownsw`, items 2 and 3. Depends on phases 1 and 2 only because it writes the
same files (`src/session-host/head-request.mjs`, its test, and `apps/fgos/src/wiring/supervision.rs`).

## Facts (main at 01ab020e9b)

- `startHeadSession` claims a planner's discussion or row before launch (`src/session-host/head-start.mjs:489-492`)
  through `fgos internal claim-planner` (`defaultClaimPlanner`, :182-194), which calls `claim_planner`
  (`apps/fgos/src/wiring/supervision.rs:1065`). Each of its git steps waits `CLAIM_WAIT_MS = 3_000` (:1036, :1120,
  :1139-1145). The reason is written at :1030-1035: `session start` runs inline in the head socket route
  (`src/session-host/head-request.mjs`, the route at about :713-740). That route is killed after 60 s, and the launch
  after the claim takes up to 45 s.
- Long verbs already escape that limit as tickets: land, widen and run go through `startTicket` / `runTicket`
  (`head-request.mjs:295`, :537), and the caller reads `fgos request result`.
- `apps/fgos/tests/supervision_verbs.rs:759`
  (`a_claim_that_finds_the_merge_slot_held_past_its_budget_is_refused_with_the_bytes_untouched_and_main_clean`) pins
  today's refusal. Its behaviour, that bytes are untouched and main stays clean after a refusal, survives with the
  ceiling as the budget.
- A shaper has no claim (it only creates a worktree, `head-start.mjs:295-297`), so nothing changes for it.

## Files

`src/session-host/head-request.mjs`, `test/session-host/head-request.test.mjs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/tests/supervision_verbs.rs`, `packages/run-supervisor/contracts/head-request.v1.json`,
`docs/platform/session-host/spec.md`, `core/skills/fgos-supervisor/SKILL.md` (and the rendered
`.agents/skills/fgos-supervisor/SKILL.md` and `plugins/fgOS/skills/fgos-supervisor/SKILL.md`, regenerated with the
skills render script in `package.json`), `changelog.d/261207-1726-planner-claim-runs-as-ticket.md`.

## Steps

1. In the head socket route, a `session start planner` whose task is a discussion or a backlog row runs as a ticket
   (`startTicket`, verb `session start`). The reply is `{ ticket }`, the same shape a land returns. The ticket runner
   calls `startHeadSession` and stores its data as the ticket result. Other personas, and a planner with no claim,
   stay inline.
2. `claim_planner` waits `BUSY_CEILING_MS` per step and `CLAIM_WAIT_MS` is removed. A plain CLI start, which has no
   socket limit, waits the same. A slot still busy past the ceiling refuses as today, with the bytes restored.
3. `packages/run-supervisor/contracts/head-request.v1.json`: the `session start` verb may answer a ticket for a
   claiming planner. `docs/platform/session-host/spec.md` §8.1 says the same. `core/skills/fgos-supervisor/SKILL.md`,
   where it starts a planner (:86, :101), reads the result with `fgos request result <ticket> --wait`. Regenerate the
   rendered copies.
4. Changelog fragment.

Tests: rework `supervision_verbs.rs:759` so the slot held past a short test budget (passed as an argument, never an env
switch) still refuses with bytes untouched. Add one case where the slot is freed within the budget and the claim is
published. `head-request.test.mjs` gets a claiming planner start answered with a ticket whose result is the started
session.

## Verify

`cargo test -p fgos --test supervision_verbs` and `node --test test/session-host/head-request.test.mjs` pass. Run
`node scripts/check-contracts.mjs` if present, or the contract golden test that owns `head-request.v1.json`
(`rg -l head-request.v1 packages/run-supervisor/rust/tests`).

## Rollback

Revert the phase commit. Phases 1 to 5 stand alone.
