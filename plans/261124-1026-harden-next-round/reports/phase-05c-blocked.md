# Phase 5c stopped: the host has no event door a script can append through

Date: 2026-12-15. Decided D (owner, 2026-12-15, chat): porting state goes back to the distill skill and the platform stops carrying it; none of (a)-(c) below was taken. The phase is done under D (`phase-05c-porting-store-to-distill.md`).

## What step 1 needs and what exists

Q-C answer (b) says `distill.mjs` "reads and appends [porting events] through the host's event door". The host's
`fgos events` route has four subcommands, `export`, `seal`, `status` and `sync`
(`packages/host-runtime/contracts/command-routes.json`, `apps/fgos/src/wiring/events.rs`). `export --stream` can read
the `project:porting` stream. No subcommand and no other verb appends an event of a caller's choosing: every native
append sits behind a domain verb (`questions`, `friction`, `metrics`, `backlog`, `gate`). The premise of (b), a host
door the script appends through, is missing.

The only writer of `porting.add` and `porting.move` today is `src/state/porting-store.mjs`, reached through the
`forgent/state/porting-store` package export (`distill.mjs` `move`, `migrate-porting-state-backfill.mjs`, and the
outside project forgent-workshop). Deleting it as step 1 says leaves `distill.mjs move` with no way to write.

## Why 5c cannot finish inside its footprint

An append door needs code in `apps/fgos` (a route, its wiring) and the route registry, none of which is in 5c's
footprint. It is also beyond the plan's rule: a generic `fgos events append` lets any caller append any registered
type to any stream (a new trust boundary), and a native `fgos porting move` is option (c), which Q-C did not pick
(RUL104: a new feature).

## Decision for the owner (five parts)

- What is happening: phase 5c cannot move porting writes off `src/state` the way Q-C (b) assumed.
- Cause: the host has no event append door for scripts; (b) presumed one.
- Options:
  - **(a) A narrow native verb `fgos porting add|move|list` in the event-store host wiring**, holding the transition
    table and the `porting-events` gate; `distill.mjs` calls it. About 1 session; one more route, no format change,
    events stay the truth (L3).
  - (b) A generic `fgos events append --stream --type --input -` limited to streams whose consumer row opts in. About
    1 session; widens the trust boundary to every opted-in stream.
  - (c) Q-C option (a) after all: `porting-log.md` becomes the truth, the stream is frozen. 0.5 session; truth leaves
    JSONL (against L3) and event-only history is orphaned.
- Recommendation: (a). It is the smallest door that keeps L3 and the outside project working, and it is the shape every
  other native consumer already has.
- Scope: phase 5c only; until answered, 5c stays `draft` and the Node porting store keeps working. No other phase
  depends on 5c except the deletions of `src/state` in 5m, which must not delete `porting{,-store}.mjs` before then.
