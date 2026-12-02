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

1. **Met.** OOMPolicy=continue is in controller/scope.rs and covers the kernel cgroup OOM killer. It did not cover systemd-oomd: on 2026-12-02 23:41:19 oomd (ManagedOOMMemoryPressure=kill on user@1000.service) killed the whole head scope at 16G during a release check, socket included. Fixed in 4f38b455f1: each release-gate step runs in its own transient scope fgos-gate-<request id>-<step> with --expand-environment=no (systemd-run --scope otherwise expands ${VAR} in step arguments), after one probe scope; without a reachable user manager, or on systemd older than 254, steps run unwrapped as before. The live breach test still skips where no user bus is reachable, so the live proof stays weak on this machine. head-socket-dead is raised by the watcher, wired in apps/fgos/src/wiring/supervision.rs through request_socket_unbound. Evidence: cargo test -p fgos-supervision --test watcher; the gate-step argv test in head_request.rs; full gate green on 2eb846e9e3 (ticket c-27509-1796233750760).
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
6. **Met.** supervisor.maxLeads is 2 in the project layer (4d775810cc, landed by the supervisor on the owner order of 2026-12-01). fgos config show answers maxLeads 2 from layer project. q-lmtooxdrgl only needs the owner to close it.
7. **Met.** fgos release check on the integrated tip 2eb846e9e3 is green (npm test exit 0, cargo test --workspace exit 0, ticket c-27509-1796233750760), landed as 4f38b455f1. Earlier gates: bbee627eeb green (c-1635-1796229913253); a3fa812b80 red on one test, from the ${VAR} expansion above (c-20905-1796232073640). Rows p-5bcerxiz6e, p-7ug5z2ekpr, p-4gmuyocd76, p-2pv5c5o25g, p-764oahrzmy and p-sflqb47hog are done in the plan-close commit. p-copmhjykio stays proposed with the gap named below. Gate history on the integration worktree:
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
- Idea, not done: the test-run directory reaper counts bytes; counting inodes too would catch quota exhaustion by many small files (raised by the previous lead; nothing measured).

## What this run learned

- The `code:implement` pool chose deepseek flash for the first runs. Three of four units ended on `output-limit`, a
  10 MB stdout cap, after about 12 minutes of reading, with no edits made. The pi stream writes about 25,000
  `message_update` events. `--provider claude` finished each phase in about 10 minutes.
- Two widens racing on `plan.md` refuse each other (`admission-path-dirty`); run them one at a time.
- Lands refused on another head's in-flight plan edit (`main-checkout-dirty-overlap`) and on an unpushed local main
  (`land-target-ahead`). Both clear within minutes.
- systemd-oomd kills whole cgroups, so OOMPolicy=continue alone does not protect a head; anything memory-heavy a head spawns needs its own scope.
- fgos land --test takes Node test files only; a Rust test path is run by node --test and fails the land gate.
- The code:implement pool fell from gemini (provider-limit) to deepseek flash, which ended execution-failure after 13 minutes with no edits; --provider claude finished each fix in under 10 minutes.

## Unresolved

- q-lmtooxdrgl: applied (4d775810cc); the owner closes it.
- q-ljgl3r3yb2 (/tmp/r vs /var/tmp/r): open for the owner; three gates on 2026-12-03 ran on /tmp/r without a space error once it was clear.
- Check checkouts release-check-chk-c-1635-1796229913253, release-check-chk-c-20905-1796232073640 and release-check-chk-c-27509-1796233750760 were not removed (fgos worktree remove exited 1); handed to the supervisor.
