# Tier 5 closing report

Plan `261204-0028-tier-5-execution-seat-binding-executor-model`. Lead `head:lead-forgent-261204-0028-tier-5-0470f`.
Asia/Saigon, 2026-12-04. Working notes: [lead-261204-0244-tier-5-lead-notes.md](lead-261204-0244-tier-5-lead-notes.md).

## Result

All nine phases are landed on main; the rows and the plan `done` wait on branch `tier-5-execution-seat-binding-executor-model/p09c` (see "For the supervisor"). Full gate: `fgos release check` green at `f0681ab4c9` (ticket `c-89924-1796334194429`: `npm test` exit 0, `cargo test --workspace` exit 0). Two earlier checks were red: the first on three Node fixtures that relied on the removed mounted-only fallback plus stale rendered views (both fixed), the second only on the holder-lock gc test, which failed on an unreadable process from another workload and passed on rerun (row p-k4tf5aerpc).

| Phase | Landed | Criterion | Result |
|---|---|---|---|
| 1 Settlement keeps what a run did | `51da293ce3` | 1 | met |
| 2 Attempts end and fall back honestly | `92a43ab255` | 2 | met |
| 3 Briefs carry their own domain | `bbcf6ae51b` | 3 | met |
| 4 Executor family has one rule | `946c4542f3` | 4 | met |
| 5 Quota reset honoured | `2148440a8e` | 5 | met |
| 6 Engine stops gating on session verbs | `23d0475f22` | 6 | met |
| 7 Small one-door gaps | `13afba10c9` | 7 | met |
| 8 Model rows and specs | `7c52ea1e72` | 8 | met |
| 9 Integrate and gate | `71d45e535b`, `91f26e6b2a` | 9 | met (this report) |

## Criteria, with the check run

1. `cargo test --workspace` green in the gate; `tests/settlement.rs` keeps `preExistingDirt` in `result.json` and
   repairs a raw newline (logged as `claimRepairs`); `tests/unit_run.rs` commits inherited `commit` edits without
   injecting the key.
2. `tests/unit_run.rs`: a start failure walks to the next member with both attempts recorded; `walk_state_of`
   (what `legality.rs:72` recomputes through) agrees with the bind for the lost-brief, rotation and step shapes;
   a read-only `code:review` seat with a clean exit and a valid outbox settles `pass`; `tests/settlement.rs` settles an
   output-limit stop as `blocked` with cause `output-limit`.
3. `rg -n 'unwrap_or\("coding"\)|unwrap_or\("code:implement"\)' packages/execution/engine/src`: no match. Brief vectors
   unchanged; the claim instructions come from one `claim_instructions_of`.
4. `knownDefect` count in `executor-model.v1.json`: 0. `golden_bind.rs` compares explain and bind on `/usr/bin/codex`;
   `golden_executor_model.rs` refuses a foreign invocation id under the mounted default.
5. `tests/accounts.rs` replays the real `Resets in 123h15m37s.` stop, caps at 7 days; `golden_decide.rs` skips an
   executor whose accounts are all quarantined; live `decide`, the seat-binding plan op and `purpose-seat` pass the
   lease overlay. One reset grammar (`reset_window_ms`, agent-protocol).
6. `rg -n 'verbs' .../transport_round/session_attempt.rs`: no match. `fgos can-i` outside a head answers through the
   native `can-i.decide` (test in `apps/fgos`). The bind-facade and node-closure door rows no longer name
   `head-start.mjs`; the two lines left are the seam rows of `execution-s-node-seam.yaml` (the head files' legitimate
   seam imports). The handover test asserts the supervisor is still running at handover, not elapsed time.
7. `reader.rs` refuses over 1 MiB as `TooLarge` (bytes read first, then decoded). The probe uses
   `findExecutableOnPath`; the criterion's `rg` still prints three `PATH` lines (a comment, the PATH handed to
   `findExecutableOnPath`, the env allowlist), none a hand walk. `head-request.test.mjs` proves a glob-covered literal
   accepted (forwarded as the covering footprint entry when only the path is covered) and an outside path refused.
   `fgos-host-runtime` is gone from `packages/seat-binding/rust/Cargo.toml`.
8. `test/architecture.test.mjs` and `test/scripts/doc-health.test.mjs` passed in the land gate; no "path prefix did not
   cover" note under `packages/execution/contracts/` or `packages/seat-binding/contracts/`; `T5-execution` names six
   components; CTR006 has `CTR006/v1` and is built; ownership views re-rendered (`fgos authority render --check`, no
   drift).
9. Rows below; gate above.

## Rows

| Row | Status | Evidence |
|---|---|---|
| p-2zlv4bmufu | done | `51da293ce3` |
| p-x6xff73pgh | done | `51da293ce3`: inherited in-scope `commit` edits are taken over and committed after a passing round |
| p-7hixnplas2 | done | `51da293ce3`: bounded repair of control characters in strings, logged as `claimRepairs` |
| p-3ffeqh36dh | done | `92a43ab255`: the shape settles `pass`; an unexplained failure names its error (`infrastructureDetail`). The 2026-11-18 run's own cause was not reproduced on current code |
| p-ppvhyiiwsq | done | `92a43ab255` |
| p-3zreemu6m3 | fixed, not closed | `92a43ab255`. The row file was never committed: it exists only untracked in the main checkout (created 2026-12-03 by a lead of plan 261203-1922) and is not in `plans/backlog.md`, so this plan cannot land a status change to it; the secretary should land it as `done` with this note |
| p-vub24ygqlv | done | `92a43ab255`: named-limit branch (cause `output-limit`); the agy byte meter itself needs an agy run record |
| p-menbgsmgoc | done | `bbcf6ae51b` |
| p-fjjefjpk22, p-ktnutm4m2f, p-zxtqzvrpy3 | done | `946c4542f3` |
| p-aotskcx4ys | done | `2148440a8e` |
| p-7vhbq46shs, p-etfeqaaz3c | done | `23d0475f22` |
| p-mvmu43qscr | done | `13afba10c9` for the run record it names; the scan's other uncapped reads are new row p-vev2ruylen |
| p-ol7sca34qj, p-3kvwrih3jc | done | `13afba10c9` |
| p-mxscp3uijh | done | `13afba10c9`, re-scoped: `fgos-execution` depends on host-runtime directly (`packages/execution/rust/Cargo.toml:12`), so "no tokio" is out of this row's reach |
| p-51f4eb7e | done | `7c52ea1e72` |
| p-kqs6fjalvh | done | `89e75d68aa` (tests `credentials.rs:1350,1404,1474`) |
| p-gwjjyeb32l | done | H20 `6c5c6d9798`, H19 `62c74e0018` |

New rows opened from this plan: p-wqmjucpx44 (bind reads the unmounted runner config while decide and execute read
the mounted one; the removed fallback hid it), p-vev2ruylen (the run scan's other uncapped reads), p-k4tf5aerpc (the
holder-lock gc upgrade test depends on which other processes run on the machine).

## Decisions taken inside the frame

- Phase 6 step 3 read as: head-start reaches bind and the account state through Execution's seam (three new ops on
  the existing execution route, reusing the facade bind and the account store); the seam rows stay. Phase 6 moved to
  wave 2 after phase 5 (shared files).
- Phase 8 kept runner's `src/runner/` path: execution-core and dispatch-transport claim the deeper directories, the
  same nesting the model uses elsewhere, so nothing is owned twice in effect.
- The recorded vector `resets in 5 minutes` now parses to 300000 ms (one reset grammar).
- A head whose persona is not in the permission table launches without a request socket (as before phase 6).
- Legacy single-command `runner.executor` with seats pinning `claude-cli-bwrap` is now refused (row p-zxtqzvrpy3);
  only test fixtures used that shape. The fixtures were corrected (`coding:discover` key), not the refusal.

## Deferred (with reason)

- `packages/work-state/rust/src/work_source.rs:366` `.unwrap_or("coding")`: outside tier 5 (work-state).
- Doctor's `checks.rs:624-626` `family_of_entry` reads an entry family without its command: outside the footprint.
- `session.verbs` still echoed by `packages/run-supervisor/contracts/controller/launch.v1.json:640` through
  `controller_launch.rs` (outside the footprint; dead input).
- No direct unit test of the claim repair function (proved through settlement).

## For the owner (RUL104; each needs a pick, none started)

p-h2bwtllngz, p-lqjyc7umub, p-i2nsdjgwuz, p-sozeraj6zq, p-bjmoxexuwi, p-nnbfsrxcss, p-oimxdmixfn (each names an owner
pick); p-zyxiffe2kh (contradicts the recorded "a stranded copy may hold the only good login" choice); p-x4qeqdvfl5 and
p-vukyn5cg3p (agent-confinement network and `/tmp` policy); the p-h4iivn52op remainder (`max_tokens` bound: the
owner's `models.json` or a pi flag that does not exist yet); drop or re-baseline plan `260930-0335`.

## For the supervisor

- Final land blocked: `fgos land tier-5-execution-seat-binding-executor-model/p09c` (the 20 closed rows, the p-3zreemu6m3 row
  created closed, and `plan.md` set `done` with phases 8 and 9 `done`) is refused `main-checkout-dirty-overlap` because
  the main checkout holds an untracked, never-committed copy of
  `plans/backlog-archive/p-3zreemu6m3-a-unit-s-fallback-attempt-is-refused-with-binding-mismatch-after-its-first-attempt-never-started-lane-pool-full.md`
  (created 2026-12-03 by a lead of plan 261203-1922). Remove that untracked file (the branch carries the same row,
  closed), then land the branch; the backlog index door needs the rows and the plan `done` in one land.

- Live items: p-ate7pcs23w, p-1837c4c7, p-ufgicxjfij, p-v2x355vbgr, p-fgi5l7xhzn, p-4bkfiw7d3j, p-d2dc4f2e.
- p-z5swnbvzm2 goes to the next late-rows plan; the agent-confinement rows (p-oqs75qwyco, p-dkkodseo63,
  p-or42hivv6m, p-qdjkc4ltoe) go to plan `261124-1853` after its re-baseline.
- Phase 1 and phase 5 fixes are not in the activated release yet: until a release with `51da293ce3` and `2148440a8e` is
  activated, a `blocked` unit's edits stay uncommitted and `decide` answers a fully quarantined executor.
- Worktrees: the land door removed each landed phase worktree it could. Superseded worktrees of this plan, every one delivered to main (their changes were re-landed as p03b and p06c) and safe to remove with `fgos worktree remove --delivered-to main`: `261204-0028-tier-5-execution-seat-binding-executor-model-p03`, `-p06`, `-p06b`. Kept on purpose: none. The release-check checkout `release-check-chk-c-70923-1796328452764` was left behind by the host (its removal exited 1)
- Event raised earlier: `land-abandoned-writer-mismatch` on p07 (d2bc56e1c40ba95d); the retry landed, nothing to
  recover.
