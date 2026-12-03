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

## Phase 6 — cause of the 12-01 incident (step 1)

From the phase-6 unit runs `unit-run-1796264238468-b31f7237` and `unit-run-1796265847116-d4446b98`:
with `GIT_DIR` set to an absolute linked-worktree gitdir (Git exports it to hooks and to children started inside a
linked worktree), `test/git/commit-parent-death.test.mjs` run directly with `node --test` (outside the harness, which
has dropped `GIT_*` since f2c833f2df) ran `git -C <temp>/repo init`. Because `GIT_DIR` outranks `-C`, and a
`GIT_DIR` not ending in `/.git` is taken as bare, that wrote `core.bare=true` into the real repository's shared
config, and its `worktree add ... linked` registered `linked` in the real repository. Not reproduced against the
real checkout (the unit sandbox forbids it); the reasoning follows Git's documented precedence.

Recheck review findings (fix unit dispatched, ticket c-469810-1796267740944):

| Finding | Disposition |
|---|---|
| `--exec-path`, `--super-prefix`, `--config-env` taken as separate-value options: `git --exec-path` refused, breaking `test/e2e/main-checkout-lock-hook-worktree-commit.test.mjs:221` | accepted |
| No proof that `worktree add` aimed at the real repo through cwd or `-C` is refused (mutation survived) | accepted |
| `commit-parent-death` worker child inherits env and cwd | accepted |
| `git -C <real gitdir> init` without `GIT_DIR` not guarded | deferred: outside criterion 6 |

## Phase 8

Review findings (fix unit dispatched, ticket c-469619-1796267730968):

| Finding | Disposition |
|---|---|
| `prepare_directories` (`driver.rs:279-290`) checks the old top-level floor record shape; new records no longer mark a custom root, breaking `test/git/native-load.test.mjs:335-344` | accepted |
| Probe logic change no longer invalidates the key by itself | accepted: comment on `floor_key` |
| `docs/platform/git/spec.md:666` names the old marker shape | deferred to phase 13 (owns the git spec) |
| Key still carries PATH/HOME/XDG_CONFIG_HOME | rejected: they change Git's behaviour; the bound of 8 covers key growth |
| The census does not reach its end in a read-only seat sandbox (addon staging fails first) | deferred: open gap, recorded; staging is outside this plan |
