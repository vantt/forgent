# Phase 10: Tier-3 model rows and specs

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until 261203-0800 is `done`; it shares `components.yaml`, `test/architecture.test.mjs` and the session-host spec with tier-2 phases 7 and 13.

Capability: `code:implement`. Wave 3, after phases 1-9 (it removes exceptions the code no longer needs). The lead lifts
it, with a land that sets the row to `ready`, once `261203-0800` is `done`. Rows: `p-mt5ckaxxjk` (model part),
`p-lbjm77jek7` (the `head-grants.mjs` reason), `p-fgnwt6jtns` (the spec line); scan defects D2, D4, D5, G9.

## Inputs

- `plan.md` Outcome 10, criterion 11; phases 6, 8 and 9 reports (the herdr capture, the event-store files, the grant
  port).
- `packages/component-authority/model/components.yaml`: event-store held exceptions (277-285); session-host
  `head-grants.mjs` (near 533); `status: designed` for questions (near 1163), agent-context-engine and
  agent-start-context (near 1683, 1708), session-host (near 558); the tier-3 rows' `paths` (no docs directories for
  event-store, observe, session-host, agent-protocol).
- `packages/component-authority/model/layers.yaml` `T3-event` meaning ("agent protocol, Observe, Event Store").
- `packages/component-authority/model/contracts.yaml`: tier-3 "path prefix did not cover" notes (for example 649-699,
  1153-1189).
- Specs: `docs/platform/questions/spec.md:8`, `agent-context-engine/spec.md:8`, `agent-start-context/spec.md:8` ("not
  built"); `event-store/spec.md:8` (cites `work/es-cutover` and the removed `fgos events migrate`) and §23.2 (715);
  `session-host/spec.md:7,199`; `observe/spec.md` and `agent-protocol/spec.md` (any Implementation line the earlier
  phases made stale).
- The wiring that proves the crates are built: `apps/fgos/src/wiring/{questions,context_engine,start_context}.rs`;
  done plans `261118-1159`, `261125-1631`, `261122-1946`, `261018-0945`.

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`packages/component-authority/model/layers.yaml`, `test/architecture.test.mjs`, `docs/platform/questions/spec.md`,
`docs/platform/agent-context-engine/spec.md`, `docs/platform/agent-start-context/spec.md`,
`docs/platform/event-store/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/observe/spec.md`,
`docs/platform/agent-protocol/spec.md`, and its report.

## Steps

1. Remove the held exceptions of `config.mjs`, `consumers.mjs` and `seal-coalescing.mjs`; rewrite `head-grants.mjs`'s
   reason to what it is now (or remove it if the port leaves nothing held). Use `fgos authority declare update` where
   it serves.
2. Set questions, agent-context-engine, agent-start-context and session-host to `live`; add each tier-3 component's
   `docs/platform/<id>/` directory to its `paths` the way questions does; name the seven components in `T3-event`'s
   meaning; drop the tier-3 stale notes from `contracts.yaml`.
3. Rewrite the Implementation lines of the five specs to match main. In the event-store spec, drop the merged branch
   and removed verb, and for each §23.2 gate item either cite its evidence (plan `261018-0945` is done) or open a
   backlog row with `fgos backlog add` and cite it.
4. Record the herdr `send-text` answer from phase 6's capture in the session-host spec, or name that no capture was
   possible.

## Verify

`node --test test/architecture.test.mjs`; `node --test test/scripts/doc-health.test.mjs`. Pass condition: criterion
11.

## Rollback

Revert the phase's merge commit.
