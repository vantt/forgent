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
