# Phase 6: independent security review of the command door

## Inputs
The merged diff of phases 1 to 5; discussion D6, D9, D10, D13, D20, D25; the risk table of `plan.md`. The reader wrote
none of it and is not given the authors' conclusions.

## Files
`plans/261229-1210-fleet-coordination/reports/security-review.md` only; no code.

## Steps
1. Trust: where `from` comes from; who can call `deliver` or write the outbox (confined head, worker, unconfined
   session); a peer that is not confirmed.
2. Injection: every field on its way into argv, paths, ticket and reply file names and call ids used as names; the
   handling of a hostile reply.
3. Replay and concurrency: redelivery, restart, the same id twice at once, late delivery, cancel half way, a crash
   between claim, record and act; two clones.
4. Switch and roles: every way to turn the switch on or to claim a role (`config patch`, project layer, environment).
5. Disclosure: paths, secrets or private text in any answer or record.
6. Abuse by a confirmed machine: queue, ticket and record growth.

Each finding has a severity, a reproduction and a proposed fix. The lead records `accepted:`, `rejected:` or `deferred:`;
an unfixed finding that lets a caller act outside the list or past the switch blocks the land.

## Verify
The report exists and every finding has a disposition.

## Rollback
None: a report.
