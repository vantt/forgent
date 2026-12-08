# Phase 3: Shaper: one working path for question, files, land and mail

Rows p-a6uqmeqbvs, p-6ock5utzfd. Criterion 3. Depends on phase 2 (its report decides what is built).

## Inputs

- `reports/shaper-refusals.md` (phase 2): the delivered/missing verdict per act. Build only what is missing.
- The same code and docs as phase 2, plus `packages/questions/rust/src/refcheck.rs`, `docs/platform/questions/spec.md`
  (answer door, "Verified external answers"), `core/skills/fgos-shaping/SKILL.md`.
- `core/instructions/owner-communication.md` (recording what the owner said is not the shaper deciding for the owner).

## Footprint

`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/src/permissions.rs`,
`packages/session-host/rust/tests/permissions.rs`, `packages/session-host/rust/tests/forwarder.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/questions/rust/src/refcheck.rs`, `packages/questions/rust/tests/**`, `apps/fgos/tests/questions_head.rs`,
`src/session-host/head-plan.mjs`, `test/session-host/head-plan.test.mjs`, `core/skills/fgos-shaping/SKILL.md`,
`plugins/fgOS/skills/fgos-shaping/SKILL.md` (generated), `docs/platform/session-host/spec.md`,
`docs/platform/questions/spec.md`, `changelog.d/261208-1813-no-waiting-shaper.md`. A path outside it that the report
names is added with `fgos supervisor widen 261208-1813-no-waiting-on-people --phase 3 --path <path> --criterion 3`.

## Steps

1. Impact analysis on the symbols to change (`decide` and the shaper row in `permissions.rs`, the head request
   policy arms, `refcheck`), with an `rg` cross-check; `head_request.rs` is large, so the `rg` cross-check is
   mandatory.
2. Tests first, one owning proof per behaviour, each titled by its behaviour (no plan or phase ids in names):
   - a confined shaper records an owner question for its own discussion through the socket;
   - a confined shaper records the owner's answer to a question of its own discussion (new `questions answer` row,
     `node` policy, ref-bound by `refcheck` to its own `ds-` ref), and a foreign-ref answer is refused;
   - a shaper lands its own `discussion/<dir>` branch, including the footprint its directory needs, and any other
     branch is refused `land-branch-not-own`;
   - mail from a shaper reaches `head:secretary-*` and `head:supervisor-*`, or the refusal names the missing grant
     (never a bare `host-failed`);
   - a refused door raises one incident event (`supervisor raise --kind coordination-help`, subject the shaper, reason
     `<door>: <refusal>`), deduplicated by event id, and the question path falls back to a mail to Miu that she records
     in the five-part form.
   One end-to-end test from a confined shaper in `tests/head_request.rs` walks the three acts of criterion 3.
3. Implement the smallest change per failing test, in the table and the existing policy arms (the table decides the
   route; no hand-kept verb list). If a door already works, do not touch it.
4. Update the shaping skill (what a shaper does when a door refuses: it raises, it does not wait) and the two specs'
   settled facts. Decision-history line in the session-host spec.
5. Changelog fragment.

## Verify

`cargo test -p fgos-session-host --test permissions --test forwarder`, `cargo test -p fgos-run-supervisor --test
head_request shaper`, `cargo test -p fgos-questions`, `cargo test -p fgos --test questions_head`,
`node --test test/session-host/head-plan.test.mjs`. Pass: every test of step 2 passes, and removing the new
`questions answer` row makes the answer test fail.

## Rollback

`git revert` the phase commit; the shaper keeps the grants it had from the earlier confined-heads work. Overlap with
the running `261208-1033` and the draft `261208-1153-*` plans on `head_request.rs` is met at land.
