# Phase 7: Daily work calls the doctrine, and the closing check

Capability: `code:implement`. Decisions: KD-D4, D5, D11, D16. Criteria 4, 12.

## Inputs

- The fragment of phase 5, the verb `fgos doc impact` of phase 3.
- `domains/coding/checks.yaml`, `domains/coding/rust/src/checks.rs` (`defaults`, `ladder`), `domains/coding/rust/src/plan/rules.rs`.
- `core/skills/_shared/plan-contract.md` §2; the skills `fgos-coding-planning`, `fgos-coding-delivering` (section Close), `fgos-coding-knowledge`; `domains/coding/task-specs/compound-learn.md`.

## Files

The footprint of row 7.

## Steps

1. `checks.yaml`: a part that holds for every language, with check `spec-impact` (`fgos doc impact --diff {base}`) and the order `close: [[spec-impact]]`. `ladder` takes the pack's order for any moment the
   pack ships; a project's own order still wins. A project that writes only `land` still gets `close`.
2. Plan check: a plan created on or after 2027-01-15 needs `specImpact` in the contract's shape to be `ready`; an older one is not asked. Shape only; whether the pages are right is the validator's.
   The date is one constant, used here and by `fgos doc impact`; phase 8 sets it finally. The fast-lane template renders `specImpact: []`. An empty list is accepted for `ready` on a `lane: fast` plan
   only, and the fast-lane text tells its lead to fill it and run the closing check before landing. A test passes the rendered plan through the check.
3. Plan contract: the key, in one table row, with a pointer to the fragment for its meaning.
4. Planning points to the moment "written and approved", and names a new Area in the approval question (KD-D16). Delivering runs `fgos coding verify --moment close` before the last land and settles what it
   names. Each is a pointer plus its command; the moment's text is not repeated.
5. Retrospective: a claim goes into the Spec page that carries it, or its `decisions/`, through the write door. Take out the evidence line, the slip, attest and handoff from the skill and the
   task-spec. The verbs stay until the second plan. The test that proved the evidence line and attest retires with that behaviour; in its place, one test proves that the
   text sends a claim to the page that carries it and names no registry verb.
6. A test: the text of each of the eight moments stands in the fragment only, and the three callers link to it.

## Verification

`cargo test -p fgos-coding`, `cargo test -p fgos-supervision fast_lane`, `node scripts/run-tests.mjs test/skills/fgos-coding-knowledge.test.mjs`, `npm run build:skills` with no second change, then `fgos coding test run --base <branch point>`.
Cases that must exist: a promised page not changed; "none" with and without a reason; a component list that fails, and one that times out (both pass with a notice); a plan older than the date; a project with no `verify.moments`.

## Rollback

Revert the phase commit and run `npm run build:skills`.
