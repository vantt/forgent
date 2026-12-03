# Lead notes — tier 2 (git, terminal, rotation)

Review dispositions and named debt, recorded at each phase checkpoint. The closing report (phase 14) reads this file.

## Phase 4 — landed at e6cbeb382e

Recheck review on the branch after fix commit c3c2f659c1.

| Finding | Disposition | Reason |
|---|---|---|
| The projection-writer skip-worktree refusal (commit bcce6bcb57) was removed by the fix commit; phase step 2 half undone | rejected (as a Node guard) | Verified on main: `materializeInstructionProjection` (`src/setup/instruction-projections.mjs:427`) writes only the AGENTS.md destination and the ledger, neither ever skip-worktree. The skip-worktree target `.fgos/instructions/effective/rules.json` is written by the host route `fgos internal context-engine compile` (Rust). A Node guard would never fire. Removal was the previous lead's deliberate instruction to the fix unit. |
| Writer-side refusal for the real skip-worktree target | deferred: named debt | The writer lives in the Rust context engine, outside this plan's footprint. Criterion 4 asks only for Inspect to report skip-worktree, which `packages/git/rust/tests/inspect.rs` proves. Backlog row p-ojh4dcf6f2 is closed at phase 14 on the remove-side check plus Inspect, with this remainder named. |
| Refusal text "matches none of the N commits reachable from it" overstates N | deferred | Wording only; polish after DoD. |
| `skip_worktree_paths` duplicates the `ls-files -v` parse in `scoped_commit.rs:1252` | deferred | Same note as above; to fold into one parser when the context-engine writer consumes it. |
| `docs/platform/git/spec.md` touched by phases 2 and 4 | accepted | Watched at the phase 2 land (rebase if it conflicts). |

Delivery by content was checked as safe: it accepts a tip only by ancestry or a tree equal to a target commit the tip does not contain, and fails closed on any Git error.

## Phase 2 — landed at c59a6b53dd

Footprint widened (criterion 2) by `packages/host-runtime/contracts/command-routes.json`,
`test/rust-host/fixtures/store-declaration-vectors.json`, `test/rust-host/command-routes.test.mjs` and
`docs/platform/host-invocation-routing/spec.md`. `supervisor done` and `events seal` now declare that they write the
store. Recheck review findings:

| Finding | Disposition |
|---|---|
| Door count in `resolve-invocation-root.yaml` stale (7, file has 6 outside its test module) | accepted, fixed 6184776650 |
| `host-invocation-routing/spec.md` still says `not inside an fgOS project` | accepted, fixed 6184776650 |
| Linked worktree of a repository whose main checkout is home counted `~/.fgos` as a project | accepted, fixed 6184776650 with a unit test |
| Land gate: `watcher tune` shape had no true vector row | accepted, fixed 47288b7034 |
| "temp dir with no `.fgos` above it" helper written three times across crates | deferred: test helpers in three crates; polish |
| Unreadable Git under `CallerTreeLocking` refuses `no-project-here` instead of naming the Git cause | deferred: error naming only; no state effect |
| `[not-in-project]` tag left in two other messages; `decision-index`/`docs-index` declare `store: open` without writing | deferred: phase 13 (git spec, model rows) or a backlog row at close |

Runner commit attribution, learned here: a file already dirty before a unit's round is committed only if that round
changes its bytes. A unit that blocks leaves its edits uncommitted; the next unit must rewrite them (here: one unit
restored the files to HEAD, the next re-applied them).

## Phase 8 — landed at 27116c1baa

The land ticket ended `runner-gone` after the push; the main checkout caught up later and the supervisor was asked
to recover chain `land-1698640-1796269496813874841-2` and remove the kept worktree. Fix b01f0b7cfe (marker accepts
both floor-record shapes) rechecked clean. Deferred: the marker helper could reuse `read_floor_file`
(`O_NOFOLLOW`, 64 KiB cap) instead of `fs::read`.

## Phase 10 — landed at 75d21af816

Cause (criterion 10), from the units' diagnosis: `containment-unproven` after a successful commit comes from the
contained-call verdict in `driver.rs`: a descendant carrying the per-call watch token (`FGOS_BORROW_WATCH`) is still
alive after the drain, so the commit (already in the ref) is reported failed and the land left main ahead of origin
with a pending chain. The cwd-unreadable `systemd`/`(sd-pam)` warnings are not the cause: they come from the
worktree-removal liveness scan (`worktree.rs`), and the verdict reads only `/proc/<pid>/environ` and domain emptiness.
Reproduced with a post-commit hook that starts a `setsid` descendant. The repository's own pre-commit hook runs only
`fgos internal lock-fd` and `fgos identity`, which start no detached child, so the production escapee of ticket
c-3049-1796145684873 was not identified. The search found a real escapee in fgOS's own code: both detached-child
doors (`fgos_process::mapped::spawn_detached`, `spawnDetachedCli`) handed the watch token on, so any store-mode fgos
verb run inside a contained Git call would leave one. Fixed at those two doors (33d8abf01f); footprint widened
(criterion 10) by `packages/process/rust/src/mapped.rs`, its test, `src/util/spawn-detached-fgos.mjs` and its new test.

Decisions recorded:
- The undo is journalled as a `RefUpdate` under the existing main-checkout catch-up binding, not a new WAL kind, so
  `fgos git recover` and `fgos git status` settle it unchanged and a rolled-back binary still parses the chain.
  Criterion 10 names no kind. The phase file's rollback note about "the new intent kind" no longer applies.
- The land undoes (rather than finishes publication of) a commit whose call ended `containment-unproven`, so main is
  never ahead of origin.

Review findings: recover recorded a never-run undo as success after an outside commit (accepted, fixed 7ae7da505d);
the supervision test depended on host containment (accepted, rewritten to assert by outcome on every host,
33d8abf01f); an unparsable observed sha read as "no commit" (accepted, fixed); race test asserts loss (accepted).
Deferred: `git status` shows an undo chain as a main-checkout catch-up (the label is only in the request digest); a
`containment-unproven` on the push call itself falls to the existing unpublished path.

## Phase 6 — landed at 8ed3ef71c0; cause of the 12-01 incident (step 1)

From the phase-6 unit runs `unit-run-1796264238468-b31f7237` and `unit-run-1796265847116-d4446b98`:
with `GIT_DIR` set to an absolute linked-worktree gitdir (Git exports it to hooks and to children started inside a
linked worktree), `test/git/commit-parent-death.test.mjs` run directly with `node --test` (outside the harness, which
has dropped `GIT_*` since f2c833f2df) ran `git -C <temp>/repo init`. Because `GIT_DIR` outranks `-C`, and a
`GIT_DIR` not ending in `/.git` is taken as bare, that wrote `core.bare=true` into the real repository's shared
config, and its `worktree add ... linked` registered `linked` in the real repository. Not reproduced against the
real checkout (the unit sandbox forbids it); the reasoning follows Git's documented precedence.

Recheck review findings (all fixed in 8d7532cfb1 unless noted):

| Finding | Disposition |
|---|---|
| `--exec-path`, `--super-prefix`, `--config-env` taken as separate-value options: `git --exec-path` refused, breaking `test/e2e/main-checkout-lock-hook-worktree-commit.test.mjs:221` | accepted |
| No proof that `worktree add` aimed at the real repo through cwd or `-C` is refused (mutation survived) | accepted |
| `commit-parent-death` worker child inherits env and cwd | accepted |
| `git -C <real gitdir> init` without `GIT_DIR` not guarded | deferred: outside criterion 6 |
| Recheck: `--config-env` and `--attr-source` take a separate value; dropping or missing them let writes through | accepted, fixed cbd3a9aa7b and a8a7a84b6f |

## Phase 8 review

Review findings (fixed in b01f0b7cfe):

| Finding | Disposition |
|---|---|
| `prepare_directories` (`driver.rs:279-290`) checks the old top-level floor record shape; new records no longer mark a custom root, breaking `test/git/native-load.test.mjs:335-344` | accepted |
| Probe logic change no longer invalidates the key by itself | accepted: comment on `floor_key` |
| `docs/platform/git/spec.md:666` names the old marker shape | deferred to phase 13 (owns the git spec) |
| Key still carries PATH/HOME/XDG_CONFIG_HOME | rejected: they change Git's behaviour; the bound of 8 covers key growth |
| The census does not reach its end in a read-only seat sandbox (addon staging fails first) | deferred: open gap, recorded; staging is outside this plan |

## Phase 9 — landed at b7f315838a

The `readGitStatus` and `recoverGitOperations` addon entries are retired; the Rust functions stay (host wiring calls
them). Footprint widened (criterion 9) by `scripts/git/e3-bench.mjs` and the door row
`compose-git-status-and-recovery.yaml`. Retired Node cases and their Rust owners (`packages/git/rust/tests/incidents.rs`):
commit-parent-death's dead-writer recovery -> `recovery_settles_scoped_commit_of_dead_writer_and_records_recoverer` and
`recovery_settles_a_chain_whose_recorded_writer_process_is_dead_with_no_identity_proof`; merge-gate's unknown-effect
Land recovery -> `status_lists_an_interrupted_land_and_changes_nothing_and_recovery_settles_it_once`; another writer's
operation kept -> `recovery_releases_the_callers_retained_land_and_only_names_another_writers` and
`recovery_keeps_live_writers_interrupted_chain_with_updated_notice`. Review: no blocking findings. Deferred: two stale
"addon" comments in `incidents.rs` (src and tests); e3-bench now reads through `listPending` (slower on a 10 000-entry
backlog, no `retainedBytes`); the real-SIGKILL cross-process case is proved only through the host verb's wiring tests.

## Phase 11 — landed at fa735620e1

`git-timeout` names the step and each step's time; each driver owns its Git program, and the floor verdict is cached
per program (the process-wide `static GIT` is gone). Footprint widened (criterion 11) by
`test/distribution/native-addon.test.mjs` and `changelog.d/261203-1210-git-timeout-steps.md`. Step 1: the 2026-11-23
load-only timeout was not reproduced; the deadline covers only the run step, so a `git-timeout` already proves the time
went into the Git child; the named times let the next one say more. p-7ww4jlg745 stays open with that remainder.
Step 4 (criterion 12, debt-ok): the macOS CI leg cannot build at all now (private `pkm-core` git dependency fetch
fails, run 47038174214 job 144019544935), so the `git-spawn-failed` log is unreadable; `mint.rs` carries the candidate
cause in a macOS-only `#[ignore]` reason. Named debt for the closing report. Recheck noted one supervision test
(`a_land_by_another_writer_settles_the_pending_chain_of_a_killed_writer_and_lands`, `land.rs:1109`) failing once under
three-crate parallel load and passing 7 reruns: suspected flake. Deferred: the native-addon failure cases assert no
message pattern; the Authority map's "build()" is `GitDriver::new` in code.

Runner facts learned (for a backlog row at close): a unit whose worker dies or blocks leaves its edits uncommitted, and
a later unit's round commits only bytes it changes, so finished edits need a restore unit (refused by policy
`pre-existing-dirt-vanished`, but it restores) and a re-apply unit. `fgos run --writes` refuses a literal path that a
footprint glob covers (`changelog.d/261203-0800-*.md`); passing the glob works.

## Phase 12 — landed at a81fe5e24b

`fgos git compact [--restore-archive]` (a subcommand of `git`) drains finished Worktree and Refs chains and moves
ledger entries older than 30 days into `fgos/git/compacted-archive`; `fgos git status` lists each retained chain's
cause; doctor shows ledger entries, KiB and days left with a counts-only read. Footprint widened (criterion 13) by
`apps/fgos/src/main.rs`, `src/cli/command-registry.mjs` and the two host-runtime contracts. 1 000-chain drain: 5.0 s
and 8.4 s (debug); worktree add 264-329 ms with the backlog, 29-176 ms after; the test compares medians of 5 adds.

| Finding | Disposition |
|---|---|
| Archiving an entry whose operation directory exists wedged all admission | accepted, fixed 35867816df, test made the real shape 12e7fc097b |
| Restore could hide a live chain under a reused id; moves could overwrite | accepted, fixed 35867816df and 12e7fc097b (re-check after link, no-replace link+unlink) |
| An interrupted move never finished on re-run | accepted, fixed 12e7fc097b |
| Doctor inspected every retained chain | accepted, fixed 12e7fc097b (counts-only read) |
| Move-record name collision, wrong error kind, weak replay assertion, single-sample latency | accepted, fixed 35867816df |
| A same-id chain started during a lock-free `--restore-archive` can still be hidden | deferred: needs a manual rollback step racing a same-id replay; named debt |
| `same_entry` follows symlinks | deferred: both directories are fgOS-owned; theoretical |
| Git spec still says Worktree/Refs chains are never compacted | moved to phase 13 (owns the git spec) |
| `test/rust-host/parity-cases/git.cases.mjs` named in the phase does not exist | rejected: no such file on main; the routes and manifest tests cover the selector |

## Phase 13 — landed at 1a931c5ccc

The addon moved to `packages/execution/node-addon` (crate `fgos-node-addon` unchanged); model rows updated (git paths
gain the two scan scripts and lose the T5/dispatcher exception; the `lib.rs` entry exception is execution-core's;
session-rotation's spec is the session-host spec); the git spec corrected for phases 8, 10 and 12. Footprint widened
(criterion 14) by three generated authority views. Review finding: the views were not re-rendered after the model
edit (accepted, fixed 8db7c0e65a with the branch host's `authority render`). The census is regenerated by the land.

## Phase 14 — parked

Release check on 1a931c5ccc: npm test green, cargo test red on one test broken by tier-3's fault throttle (closing
report). Rows set on the p14 branch (57e260ff70). Lifts when the tier-3 plan fixes that test.
