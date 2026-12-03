# Closing report — tier 2 (git, terminal, rotation)

Status: done. Phases 1-14 landed; the full gate went green on release check run 10 (c-1578-1796301627461, tip
f81fd9d509), after which the p14 row updates landed and the plan was set `done`. Review dispositions per phase:
[lead notes](lead-261203-1017-tier-2-lead-notes.md).

## Gate (criterion 15)

`fgos release check --worktree <p14 worktree at 1a931c5ccc>` (ticket c-3105043-1796284056760):

- `npm test --test-concurrency=6`: exit 0.
- `cargo test --workspace`: exit 101, one failure:
  `apps/fgos/tests/cli_tests.rs:3208` `lock_status_runs_the_doors_through_the_binary_and_starts_no_node` expects 2
  `event-store-end-trigger` records and gets 1. Reproduced 3/3 on its own. Cause: commit 290f267ae3 of plan
  `261203-0930-tier-3-event-store-observe-session-host-protocol` (phase 1) throttles invocation-fault records to one
  per 60 s per fault key through a cross-process sidecar; the test's second, dispatched run has the same key. The
  tier-3 land gates do not run `cargo test`, so it reached main. Raised to the supervisor (event e48e8634c3b316cd); the
  fix sits in the tier-3 plan. When it lands, the lead reruns the release check, lands the p14 branch (row updates)
  and sets the plan `done`.

## Gate reruns

| Run | Ticket | Tip | npm test | cargo test | Failing tests |
|---|---|---|---|---|---|
| 1 | c-3105043-1796284056760 | 1a931c5ccc | green | red | `cli_tests.rs:3208` (tier-3 throttle; fixed on main by tier-3, 76bbae0b82) |
| 2 | c-3123092-1796285659004 | 55238bb376 | red | red | `run-tests.test.mjs:794` detached seal child ENOENT; `fgctl git_wal_activation_gate.rs:349` (unreadable argv/cwd process) |
| 3 | c-3125902-1796286985696 | bc3c58d175 | green | red | `questions_head.rs:983` EventStoreLockTimeout |
| 4 | c-3136100-1796289196459 | bc3c58d175 | red | red | `questions_head.rs:983` again; `run-test-canary.test.mjs:363`, `run-tests.test.mjs` real-run cases, driver-loop scout test |
| 5 | c-2840-1796290723772 | bc3c58d175 | red | red | `questions_head.rs:983` again; `run-tests.test.mjs:298` real-run CPU case (1 !== 0); `test/runner/loop.test.mjs:2073,2103` startupReap cases, `git-addon-unavailable: digest mismatch` |
| 6 | c-1509-1796292190386 | bc3c58d175 | green | red | `questions_head.rs:983` again (EventStoreLockTimeout, answer refused instead of a `lock-busy` ticket) |
| 7 | c-2926-1796294952094 | c09e79a124 | green | red | `run-supervisor/tests/head_request.rs:2940` `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` (this plan's phase 2; fixed in run 8) |
| 8 | c-6331-1796296760017 | 9da38e2797 | red | green | `test/scripts/mailbox-live-confined.test.mjs:333` orphan sweep `processesGone` (outside this plan) |
| 9 | c-3960-1796299729474 | f81fd9d509 | green | red | `packages/process/rust/src/mapped.rs:1138` (outside this plan; suspected race tracked as p-3cqqsdefmb), load about 89 |
| 10 | c-1578-1796301627461 | f81fd9d509 | green | green | none |

Run 5 started at 16:38 on the supervisor's "load is low" mail (1-min load 6.5), but the tier-3 p04c land began at
16:39 and the 5-min load rose to about 60 during the run. None of its failing tests is touched by this plan (last
changes: run-tests real-run cases 2a1868bb8f and bd56ae029b, `loop.test.mjs` 07423e4274). The digest mismatch looks
like the checkout's staged addon (`.fgos/runtime/git-addon/<checkout>/`) being restaged while test files load it;
unproven, and handed to the supervisor's gate-load row p-lkankv25yz. Following the supervisor's rule, phase 14 stays
parked. The lead head cannot run tests itself (its checkout view is read-only), so "passes alone" for run 5 rests on
the earlier runs.

Run 6 started at 17:03 on the supervisor's second quiet-slot mail (1-min load 4.4, no land running); npm test was
green, and the 1-min load reached 95 by the end of the cargo leg. Only `questions_head.rs:983` failed, the fourth
run in a row on that test; it is the main candidate for p-lkankv25yz. Following the supervisor's rule, phase 14 stays
parked and no retry follows.

Run 7 followed the tier-3 fix 26e2dee9ed (p14 re-integrated onto main by a sync-only unit, merge c09e79a124).
`questions_head.rs:983` passed. The one Rust failure was this plan's own: the forwarded-raise fixture in
`packages/run-supervisor/rust/tests/head_request.rs` set the child's `HOME` to the same directory it served as the
project root, and phase 2's invocation root door rightly refuses the home directory's `.fgos` as a project store.
The test skips by name when confined (8528595e49), so only an unconfined run (the release check, CI) sees it; main
has been red there since c59a6b53dd. Phase 14 was widened by that file for criterion 2 (6a30f5318d); the fix gives
the child a separate `home` directory and changes no assertion (9da38e2797, reviewed by the lead: five lines, fixture
only). Run 8 proved it: cargo green. npm went red on one test outside this plan, `mailbox-live-confined.test.mjs:333`
(the orphan sweep's processes not gone within its wait; 15-minute load about 25). The JS content of run 8 equals run
7's, where npm was green; no blind rerun follows (supervisor event c46632a4de09b79a, phase 14 parked, lifts: supervisor).

The same fix, byte-identical, sits on branch `tier-2-git-terminal-rotation-one-door/p14b` for landing on its own,
because main needs it now. Its land (c-8841-1796298550499) was refused by main's own state:
`check-decision-citation-drift` finds `plans/backlog/p-bjxsvxtrhk-...md:21` citing ADR0055 with no gloss, a row
another plan's lead wrote; that refuses every branch land until fixed (supervisor event 0f6b5c26ba6905cd). The release
check checkout `forgent-worktrees/release-check-chk-c-6331-1796296760017` was kept (removal exit 1) and handed to the
supervisor in the same event.

Run 9 (tip f81fd9d509 = main + the row updates, after the p14b fixture fix landed on main as c5e16e68e8) had npm
green and one Rust failure outside this plan, `packages/process/rust/src/mapped.rs:1138`, at a load of about 89; the
supervisor tracked the suspected race as p-3cqqsdefmb (event 004a9dc530149a8d) and asked for one more run. Run 10, on
the same tip, started at a 1-minute load of about 10 (it peaked near 155 during the cargo leg) and was green on both
legs (npm exit 0, cargo exit 0) in 48 minutes. Criterion 15 is met.

Each failing Rust test passed alone 3/3 in this session (questions_head 13/13, fgctl gate 3/3, cli_tests before the
throttle). None of them is in this plan's footprint. bc3c58d175 differs from main only by the 31 backlog rows.

## Criteria

| # | Mark | Result | Proof |
|---|---|---|---|
| 1 | core | met | phase 1 f823fd9bf5; `cargo test -p fgos-git -p fgos-identity -p fgos-config -p fgos-distribution` green in the phase run |
| 2 | core | met | phase 2 c59a6b53dd; `invocation_root` 10, `invocation_doors` 19, `cli_tests` 118 in the phase runs; land gate green |
| 3 | core | met | phase 3 ea7aee6f28 |
| 4 | core | met | phase 4 e6cbeb382e; `tests/worktree.rs` delivery by content, `tests/inspect.rs` skip-worktree |
| 5 | core | met | phase 5 e54a0755f6; the phase 13 review re-ran the scan after the addon move: 0 undeclared |
| 6 | core | met | phase 6 8ed3ef71c0; guard tests 13/13, e2e lock-hook test 15/15; main `core.bare` false and worktree list unchanged before the land |
| 7 | core | met | phase 7 ae4a82feb2 |
| 8 | core | met | phase 8 27116c1baa; floor tests 9/9 and the Node umask repair test pass |
| 9 | core | met | phase 9 b7f315838a; the `rg` is empty; `tests/incidents.rs` owns another writer's operation (named in the lead notes) |
| 10 | core | met | phase 10 75d21af816; cause named below |
| 11 | core | met | phase 11 fa735620e1; `rg -n 'set_var\("PATH"'` empty; the staging-cleanup test is in `test/distribution/native-addon.test.mjs` |
| 12 | debt-ok | debt | `mint.rs` carries the candidate cause in a macOS-only `#[ignore]`; the macOS CI leg fails before the tests (private `pkm-core` git dependency fetch), run 47038174214, job 144019544935 |
| 13 | core | met | phase 12 a81fe5e24b; 1 000-chain drain with medians of 5 adds; doctor counts-only; `fgos git status` lists causes; `node --test test/rust-host/` ran in the land gate (routes and manifest tests) |
| 14 | core | met | phase 13 1a931c5ccc; `cargo build -p fgos-node-addon`, `cargo metadata --locked`, authority render `--check` clean; architecture test 101/102 in review, the one failure an unshipped addon in the review sandbox, and green in the land gate |
| 15 | core | met | release check run 10 c-1578-1796301627461 on f81fd9d509 green (npm and cargo); rows landed from branch `tier-2-git-terminal-rotation-one-door/p14` |

## Rows

Done (27), each with its phase and land commit in the row: p-35qnlm4om2, p-io2gcpqudb, p-wzpwaigt6j (phase 1);
p-xkkoaq6eoh, p-svch6wlwn3, p-yp3akvwsvx (2); p-2xeig6lt7n, p-imgwkzc7zs, p-wwjdxn3mgx (3); p-t5cqbsbdnd,
p-ojh4dcf6f2 (4); p-7aqs6rhb2k, p-rjtloumx6o, p-vcoaluq6ix, p-vjf66nirrr (5); p-rx55njw5fq (6); p-3xq25pxnbk (7);
p-ez232qhrbo, p-kum6n4k3wf (8); p-t7lplkrfue (9); p-4ivt56ugjp, p-j4sbto5mzu (10); p-5pdhc3hexl (11);
p-yx3a7mmhz6, p-djrgdijd2c, p-psi2tkvfxm (12); p-siokth5z3p (13).

Open, with the reason in the row:

- p-w26qcthj37: the floor part is fixed (phase 8); the census still cannot finish in a read-only seat sandbox because
  addon staging fails first.
- p-7ww4jlg745: `git-timeout` names the step and its times; the 2026-11-23 load-only timeout was not reproduced, so no
  measured cause is fixed yet.
- p-jjusaqtge3: criterion 12 debt above.
- p-d2dc4f2e: tier-2 part done before this plan (`core.rs:641,697-725`, tests `core_failures.rs:569-675`); area moved
  to `execution-core` for the rest.

## Causes

- **12-01 bare checkout (phase 6).** With `GIT_DIR` set to an absolute linked-worktree gitdir (Git exports it to hooks
  and to children started inside a linked worktree), `test/git/commit-parent-death.test.mjs` run directly with
  `node --test` ran `git -C <temp>/repo init`. `GIT_DIR` outranks `-C`, and a `GIT_DIR` not ending in `/.git` is taken
  as bare, so it wrote `core.bare=true` into the real repository and its `worktree add` registered `linked` there. The
  harness already dropped `GIT_*`; the fixture and the guard now do too.
- **containment-unproven after a land's commit (phase 10).** The contained-call verdict reports a commit that already
  moved the ref as failed when a descendant carrying the per-call watch token (`FGOS_BORROW_WATCH`) outlives the
  drain. The `systemd`/`(sd-pam)` cwd warnings are unrelated. The production escapee of ticket c-3049-1796145684873
  was not identified (the repository's pre-commit hook starts no detached child). One real escapee in fgOS's own code
  was found and fixed: both detached-spawn doors handed the token to their children. The land now undoes such a commit
  in the same land, so main is never left ahead of origin.

## Named debt

- Writer-side skip-worktree refusal for `.fgos/instructions/effective/rules.json` (Rust context engine), from
  p-ojh4dcf6f2.
- A same-id chain started during a lock-free `fgos git compact --restore-archive` can still be hidden (rollback-only
  step racing a same-id replay).
- macOS CI leg cannot build (private `pkm-core` dependency), hiding p-jjusaqtge3.
- Suspected flakes seen under parallel load, each passing on rerun: supervision
  `a_land_by_another_writer_settles_the_pending_chain_of_a_killed_writer_and_lands` (`land.rs:1109`), git
  `ref_admission_refuses_busy_and_does_not_settle_while_a_dead_writers_operation_lock_is_held` (`refs_remote.rs:1256`).

## Handed on

- p-lkbkcthzmi: the owner's token-cost threshold; to the secretary.
- p-kkkgpg6dzc: rotation use cases to Rust, plan 2 of `ds-wham5txfkv`.
- `q-o3phawkaug` split row: not opened during this plan.
- Step-0 cleanup entries for plans `261018-0914` and `261106-1216`: the supervisor's `cleanup-list.md`.

## Process findings (for backlog rows)

- The decide door answered gemini for `code:implement` all day while gemini's quota was exhausted (about 123 h); every
  unit here ran on `--provider claude`. Raised as event 80daeb5cad55fdbf; a backlog row on quota-aware decide exists
  (p-aotskcx4ys).
- A unit whose worker dies or blocks leaves its edits uncommitted, and a later unit commits only bytes its own round
  changes. Finished edits then need a restore unit (refused by policy `pre-existing-dirt-vanished`, but it restores)
  and a re-apply unit. Hit three times (phases 2, 11, 12).
- `fgos run --writes` refuses a literal path that a footprint glob covers (`changelog.d/261203-0800-*.md`), and
  `plans/backlog/p-*.md` where the footprint lists per-row globs; passing the footprint's own glob works.
- A plan's land gates that skip `cargo test` let a Rust test break main unseen (the tier-3 throttle above).

## Tier check against ds-mqxkeqf44j §6

The tier closes when the §6 checks pass with the component-authority gate. Every tier-2 row is done or open with a
reason, the authority views render with no drift, and the one-door scan reports 0 undeclared. The green full gate
(run 10) completes the check: tier 2 is closed.
