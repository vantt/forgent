# Phase 18: Fewer spawned children on the `fgos backlog query` read path

Done: landed on main as a509fc7c0a (branch tip 7b3867e8ba; the supervisor ran `cargo test -p fgos --test backlog_door` unconfined, 24 passed). `backlog show` now folds the record stream once; `query` is unchanged. Criterion 6 stays named debt (row p-razedv4um5); bench in reports/query-bench.md.

Status: ready. Capability: code:implement. Criterion 6 (`[core]`, 100 ms median). Owner answer to q-owwkoecwk2 (2026-12-14): A, tune the query path, then re-bench; scope: the read path of `fgos backlog query` and its bench only, no criterion or limit changes.

## Inputs
- `reports/query-bench.md`: 158-163 ms before, 118-143 ms after stop-self-congestion phase 4 (lazy shipped registry, release 64bd8556b2). The last trace found 9 git children per query, each inside its own bwrap, plus one bwrap probe: four config reads, a rev-parse, a for-each-ref, two cat-file and an ls-tree. `fgos version` takes about 4 ms.
- The read path: `apps/fgos/src/wiring/backlog_host.rs` (`serve_call`, `with_door`, `StoreItemLog::open`), `apps/fgos/src/wiring/backlog_door.rs` (`Door::view`, `Door::query`, a full `read_since(0)` fold), `apps/fgos/src/wiring/identity_log.rs` (`open_store`, `envelopes`), the caller resolution done before `serve_call`.
- `packages/event-store/rust/tests/read_head_children.rs`: the owning proof of how many git children an Event Store read starts; extend it, do not add a parallel one.
- Do not overlap stop-self-congestion phase 5 (release verified at activation, `apps/fgos/src/legacy_exec.rs`): that plan owns the per-call release verification.

## Footprint
- `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/identity_log.rs`, `apps/fgos/tests/backlog_door.rs`
- Anything else the measurement proves is on the read path goes in `needsWrites` with the measurement; the lead widens through `fgos supervisor widen ... --criterion 6`.

## Steps
1. Measure first: trace one `fgos backlog query ready --json` run of the working-tree build (`npm run fgos:dev -- backlog query ready --json`) and attribute every spawned child and the wall time to the code that starts it. Write the table into the result summary.
2. Remove the children a read does not need: a read verb (`show`, `query`) takes no write admission, no caller resolution beyond what the read itself uses, and reads the record's ref and config once per call, not once per consumer. Reuse the Event Store's existing read door; add no cache file and no second read mechanism (L10).
3. Extend the owning proofs: the child count of one query in `read_head_children.rs` or `apps/fgos/tests/backlog_door.rs` (whichever owns the path you cut), asserted as an exact count, not a bound.
4. Re-run the bench of phase 16 step 4 on the working-tree build and put the table in the summary (phase 16 re-runs it on the activated release).

## Verify
`cargo test -p fgos --test backlog_door` and the touched crate's tests pass; the child count of one query is lower than before and asserted exactly.

## Rollback
`git revert` the phase commit.
