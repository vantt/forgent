# Phase 5 gate fix report

1. Authority: `cargo run -p fgos -- authority render` regenerated the three blocks (component-boundary, README owner table, architecture-map layerings). `cargo test -p fgos --test authority`: 7 passed. (`npm run fgos:dev` needed approval in this session; the cargo run is the same host.)
2. `fgos-case-doors.test.mjs`: `builtCase` now uses the real tree digest (`digestSubject({tree:['src/a']}, tmp)`) for the delivery milestone and its receipt. Both tests pass; the :140 pid-file ENOENT was the same stale refusal.
3. Refusal restored: the port still computes no digest. When a delivery milestone's activity passed but no tested digest is known, `proposedAchievements` returns `refused: [{milestone, reason:'receipt-missing'}]`; the settle payload carries it (empty `achieved` kept, as the port test pins); the projection fold pushes it onto `refusedAchievements`. Name kept: `receipt-missing`. `conductor-case.test.mjs` "proven" step needed a fixture fix: its verify evaluation now carries `testedDigest` of the tree in the worktree (real value, as the harness verify records).

## Other fixtures with made-up delivery digests
Not changed (all pass; they fold ledgers via `projectCase` or use no on-disk tree): `test/workflow/case-admission.test.mjs` (sha256:child, lines 39/102/104), plus `subjectDigest: 'sha256:...'` on settles in case-authority, case-projection, case-runtime, case-verbs, propose, case-admission-port tests. Any that read via `readCaseProjection` with a writes-scope tree would read stale; none failed.

## Environment failures (unrelated)
In this sandbox 4 tests fail on `bwrap: No permissions to create a new namespace` (confinement probe): conductor-case 94/156/189 and case-verbs 129 ("close: refused while consent gate parked", unit run fails confinement). Not caused by these changes; need a host with user namespaces.

Result: 179/183 of the listed test files pass; the 4 are the confinement ones.
