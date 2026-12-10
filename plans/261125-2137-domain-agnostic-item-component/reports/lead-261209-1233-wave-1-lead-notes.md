# Wave 1 lead notes (phases 1, 2, 3)

Lead: head:lead-forgent-261125-2137-domain-80dbe. Started 2026-12-09 11:10 (Asia/Saigon).

## State

| phase | branch | commits | review | land |
|---|---|---|---|---|
| 1 | domain-agnostic-item-component/p01 | 3 | 2 blocking fixed (contracts.yaml repoint, stale rendered views) | not tried; held by the census widen collision |
| 2 | domain-agnostic-item-component/p02 | 4 | 3 accepted findings fixed, 2 rejected | wal-record-too-large (p-emk3d4batf), then worktree-admin-held; held by the census widen collision |
| 3 | domain-agnostic-item-component/p03 | 5 | step 4 blocking fixed; split-string guard dodge rejected and replaced by a contract file; payload entry added | resource-busy, then wal-record-too-large, then plan-contract-check exclusion-in-one-layer |

## Lead decisions

- Phase 1 leaves `packages/work-item/` out of the `work-item` row's paths (the doc check refuses a dead backticked
  path); phase 4 adds it. Carried into phase-04's brief.
- Phase 3's root stage list lives in `packages/work-item/contracts/work-item-vocabulary.v2.json`, read by
  `src/workflow/definition.mjs`, shipped through `package.json` `files`; phase 4 extends that file and registers it in
  `contracts.yaml`. Carried into phase-04's brief.
- The `work-item` row's `owns` list and lifecycle aliases are narrowed by phase 10. Carried into phase-10's brief.
- Widened by `fgos supervisor widen` (criterion 7): phase 3 gets `src/workflow/definition.mjs`,
  `domains/coding/workflows/feature.yaml`, `domains/coding/workflows/bugfix.yaml`, `test/workflow/definition.test.mjs`,
  `package.json`. Criterion 13: `packages/git/contracts/mutation-census.v1.json` for phases 1, 2, 3.

## Review dispositions

Phase 2: warning on finished plans accepted (fixed); duplicated link parsing accepted (fixed); missing fence test
accepted (fixed); H1 not ending Steps rejected (no real phase file has one); mixed fence markers rejected (rare, no
phase file uses them).

Phase 3: step 4 not done accepted (fixed); stale work.mjs comment accepted (fixed); layer helper disagreement
accepted (fixed); e2e test not naming its owning proof accepted (fixed); paused in the herdr DOING box deferred (noted
in the phase report); defaults keyed by layer-a only deferred to phase 5; layer check not run at build rejected (it
follows the existing validateWorkflow pattern).

Phase 1: contracts.yaml repoint accepted (fixed); stale governance and system-overview views accepted (fixed by
hand, render not runnable in any sandbox here; the land's regenerate re-renders); owns list deferred to phase 10;
report accuracy accepted (fixed); workflow/spec.md prose accepted (fixed).

## Blocker history

2026-12-09 13:55: the three census widens (criterion 13) put one path into phases 1, 2 and 3 of one wave, and
plan-contract-check refused `exclusion-in-one-layer` (q-6z5u5hxwcn asked to delete two widens by hand). Lead decision
instead (order of units): phases 1, 2, 3 run in waves 1, 2, 3 and every later wave moves by two (commit 23603933ea);
that land wrote all pending widens into plan.md and the check passed, so q-6z5u5hxwcn is moot (event 7ddddf8c04fd36d1).

Phase 1 landed: `c41f9cd02c land domain-agnostic-item-component/p01` on origin/main. Its ticket
c-4492-1796799469033 reported `git-timeout` at publish after the push; raised for `fgos git recover`
(event fd289faae0c59bd1).

## Blocker now

The phase 2 land (ticket c-6179-1796800466027) refused `wal-record-too-large` again (p-emk3d4batf: regenerate puts
every glob-matched file into the WAL intent once anything differs). The workaround is to merge the trunk into the
branch, run `land.regenerate` and commit, so the land regenerates nothing; no lead or worker sandbox can run
`build:skills` or the census scan (read-only `.fgos/runtime/git-addon`). Phase 2 is parked on the supervisor; phase 3
will need the same chore after phase 2 lands.

## Environment limits seen

- The lead sandbox and the worker sandbox both hide the tracked `.fgos` files and cannot write the shared cargo
  target, so `npm run build:skills`, `fgos authority render`, `node scripts/run-tests.mjs` and cargo tests do not run
  here; the land gates and the final `fgos release check` carry those proofs.

## Phase 8 review dispositions (2026-12-10)

Two reviews of the branch after units 1-6 and 5b. The lead checked the two blocking door findings against the code
(`backlog_host.rs` numbers envelopes by position; `Door::envelope` checks base and key outside any lock, and
`View::apply` does not check them again). Accepted: A1 positional sequence, A2 checks outside the critical section,
A3 `cargo fmt`; B1-B9 (pending clear, pending store copy, add ordering and duplicate id, `set` retry, `set` flag drop,
near-duplicate search over pending rows, lenient reader, reads needing a head, duplicate id in the index); C1-C6 nits.
C7 is accepted as a rename. The two-clone claim test is deferred with the git claim adapter until q-zgdzw5lgfm is
answered. The brief is `phase-08-review-fixes.md`, dispatched as unit 7 (`fgos run`, capability code:implement).
Footprint: the widen for criterion 1 (event-store consumers, host-runtime routes, annotations, catalog,
test/rust-host) answered every path `unchanged`.

Recheck of units 7-9 (2026-12-10): A1-C7 fixed (A3 by the unit's claim; the gate runs fmt). Units 8-9 replaced the
borrowed identity-directory lock with a `work-item-record` registry row and did B6 after widens for criteria 11 and 14.
New findings: count-based base versions accept a dependent of a lost event across machines (accepted, base = last
accepted key); the near-duplicate search and mirror run unlocked (accepted); machine-scope lock (accepted, repo scope);
moving `sequences` in answers (accepted); stale view.rs comments (accepted); B4/B5 tests (accepted). Deferred:
`StoreLog::append` passes no held ranks (the Event Store's port, outside this plan); a cross-process lock test (a
thread test exists). Unit 10 carries the accepted ones.

## Phase 8 closed (2026-12-10 18:30)

Phase 8 landed as `13fe2bd868`. The claim adapter over the Git Remote port and the `claim` registration wait on
q-zgdzw5lgfm; they move to phase 8b (parked, lifts q-zgdzw5lgfm), and phase 17 now depends on 8b. Phase 9's
same-file precondition holds (261207-1357 phase 2 and 261205-1653 phase 9 are `done` on main). Wave 8 (9, 10, 12) starts.
