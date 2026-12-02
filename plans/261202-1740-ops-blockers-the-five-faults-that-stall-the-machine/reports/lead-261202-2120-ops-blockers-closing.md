# Ops blockers: lead closing report

Lead: head:lead-forgent-261202-1740-ops-bl-26ed6. Written 2026-12-02 (Asia/Saigon).

## Outcome

All four fault phases are on main. Phase 5 (integration) has its changelog fragment, its row statuses and one gate
fix on branch `ops-blockers-the-five-faults-that-stall-the-machine/p05`.

| Phase | Landed on main | Review rounds |
|---|---|---|
| 1. The request socket outlives an OOM | `d52baa0a34` | 1 review, 1 fix unit, 1 rustfmt unit |
| 2. Wake: supervisor ends, expired login not live, plan cap | `348bbcd298` | 1 review, 4 fix units, 1 recheck |
| 3. Leftovers reaped | `85a58bc608` | 1 review, 1 fix unit, 1 recheck |
| 4. Dirty unit work can be committed | `969d9f2a87`, `cde930b013` | 1 review, 2 fix units before land, 1 recheck, 1 fix unit after land |

## Acceptance criteria

1. **Met, with a weak live proof.** `OOMPolicy=continue` is in `controller/scope.rs`. The live breach test fails if
   the scope is stopped, and it checks that a unix-socket sibling still answers after the kill. It skips by name where
   no user bus is reachable, and it skipped in every sandbox and lead shell used here, so the live breach is unproven
   on this machine. `head-socket-dead` is raised by the watcher, wired in `apps/fgos/src/wiring/supervision.rs`
   through the one judgment `request_socket_unbound`. Evidence: `cargo test -p fgos-supervision --test watcher` and the
   wiring test `a_live_head_whose_request_socket_is_not_bound_is_reported_dead_with_a_stable_since`.
2. **Met.** A finished (`Idle`) or `LoggedOut` supervisor is replaced on wake, after the start grace and the backoff
   check. Logged out requires an idle pane plus the agent CLI's own notice, so a working pane is never stopped.
   `session read` answers `activity`, and rotate stops a head only when that answer is `logged-out`. Evidence:
   `cargo test -p fgos-supervision --test wake`, `node --test test/session-rotation/rotate.test.mjs`.
3. **Met.** One count, `lead_load`, is used by admission, the keeper and `supervisor plans`. It counts running plans,
   leadless ones included, plus live leads no running plan accounts for. The hold code is `held-max-leads`, and no
   plan is edited. The doc line is identical in the schema and the standard.
4. **Met for gate-run tests; one gap named.** Every dead release ticket is settled or named, also under linked
   worktrees. The guard is keyed on the main checkout plus the checkout's canonical path. Test-run directories carry
   an owner marker, the anchor included, and are removed and swept. Gap: see debt below.
5. **Met.** A passing run commits inherited dirt inside `writes`, pinned to its settle hash and checked on the staged
   blob. Otherwise it refuses with a named `pre-existing-dirt-*` code. End-to-end tests are in
   `packages/execution/engine/tests/unit_run.rs`.
6. **Waiting.** `supervisor.maxLeads` is 4. The supervisor got `ask` from `fgos can-i` for `config set
   supervisor.maxLeads` and filed owner question `q-lmtooxdrgl` with the exact argv.
7. **Rows ready; gate pending.** The land door refuses a `done` row while its plan is `running`
   (`drift-done-item-plan-running`). So these rows carry a "fixed by plan 261202-1740" note with their commits
   (landed `176ffe729a`) and are set `done` in the plan-close commit: p-5bcerxiz6e, p-7ug5z2ekpr, p-2pv5c5o25g,
   p-764oahrzmy and p-sflqb47hog. Two stay `proposed` with a reason: p-4gmuyocd76 waits on the host step, and
   p-copmhjykio has the gap below. Gate history on the integration worktree:
   - The first gate had `cargo test --workspace` green and npm red, on one test only:
     `test-select-mutate.test.mjs` hit `Disk quota exceeded` in `/tmp/r`.
   - Cause: the test built a cold multi-GB cargo target with its own `mkdtemp` in `/tmp`. It now builds through the
     production door `createMutationRunDir` (`c698fe1f8b`, widened under criterion 7). This also names the cause of
     row p-3rynn6ad5a (5 of 15 gates red).
   - On the next two gates (`c-62290-1796222152621`, `c-83254-1796223520778`, tip `c698fe1f8b`) npm was green
     (6660 tests, 0 failed). Cargo had 2-3 `fgos-git` publication tests red on `No space left on device`. The same 44
     tests pass on that tip with `TMPDIR` outside `/tmp/r` and peak at about 384 MB of temp, so `/tmp/r` was nearly
     full from other activity. This was raised to the supervisor (event `eb4862ed4c68da0a`).
   - Phase 5 is parked until `/tmp/r` is cleared and the gate is green, and until `q-lmtooxdrgl` is answered.

## Named debt (criteria marked core, remainders outside this plan's footprint)

- p-copmhjykio: a run in a PID namespace made without the gate (bare `bwrap --unshare-pid`, no `FGOS_PIDNS_ANCHOR`)
  records no anchor, so its directory is never swept. Directories made before `85a58bc608` have no marker and are never
  swept either. Nothing guesses death from age.
- The gate's `oom` report: a gate whose child is OOM-killed still reports through the existing codes. Mapping it to an
  explicit `oom` code lives in `head_request.rs` and was not in the criteria.
- Non-blocking review leftovers in phase 3: the reap guard falls back to the current root when the main checkout cannot
  be resolved, and linked release checkouts are scanned as roots, which is harmless.
- Non-blocking leftovers in phase 4: a lossy git clean filter would refuse by name instead of committing.

## What this run learned

- The `code:implement` pool chose deepseek flash for the first runs. Three of four units ended on `output-limit`, a
  10 MB stdout cap, after about 12 minutes of reading, with no edits made. The pi stream writes about 25,000
  `message_update` events. `--provider claude` finished each phase in about 10 minutes.
- Two widens racing on `plan.md` refuse each other (`admission-path-dirty`); run them one at a time.
- Lands refused on another head's in-flight plan edit (`main-checkout-dirty-overlap`) and on an unpushed local main
  (`land-target-ahead`). Both clear within minutes.

## Unresolved

- `q-lmtooxdrgl` (owner): set `supervisor.maxLeads` to 2. Criterion 6 and row p-4gmuyocd76 wait on it.
- `/tmp/r` quota exhaustion during gates (supervisor event `eb4862ed4c68da0a`).
