# Phase 4e: integration, re-measure and close

## Outcome

The 20 slowest files of the 2026-12-12 profile are each cut or reported. Seventeen were cut and three had nothing honest to cut: `release-tree`, `playbook-observable-order` and `advisory-m-contracts`, each with its reason in its phase report. Across 4b-4d, 39 tests were retired or merged into an owner and 4 were added, and each retired test names its owner. Every merged case was checked by a seeded mutation: 24 mutations, all caught. On the merged tree the top-20 files cost 1402 s CPU, against 1539 s at the branch point; without `closing-block`, whose cost swings with load, they cost 1083 s against 1444 s (−25%). The suite still runs 489 s wall, above the 300 s line, so DQ1 (b) went to the owner as `q-ytrch7mqcy`.

## Integration

The branches `plan/test-gov-p4b` (`aeea67ce47`), `plan/test-gov-p4c` (`e3a0665b57`) and `plan/test-gov-p4d` (`8e857471ab`) were merged into `plan/test-gov-p4` with no conflict; their footprints are disjoint. The branch was then rebased on `origin/main` `fd3e9a6b3a`, 34 commits past the profiled base, including phases 8b, 9 and 12 of `261125-2137-domain-agnostic-item-component`. Those phases touch none of this plan's files. The rebased commits are 4b `aba82ea207`, 4c `64fed19f71` and 4d `ed647417c8`.

## Closing gate

`fgos release check --worktree <path>` is granted to a lead head session (it refuses outside a session with `FGOS_HEAD_REQUEST_SOCKET`). This plan ran from a plain session, so the land machine runs that host step. This phase ran its checks directly on the merged tree:

- **npm test, full run on `ed647417c8`.** fg-server, 24 CPUs. Load at start was 3.63; the 1-minute load during the run had a median of 20 and a maximum of 32, all from the suite itself. Result: 6517 tests, 6421 pass, 74 fail, 22 skipped, exit 1.
  - Before (branch point `d942ddd3f5`, phase 4a run B): `suite: 505 files, 6127 test() calls, 6130 Rust tests, 417 s wall, 5340 s CPU`.
  - After: `suite: 505 files, 6093 test() calls, 6178 Rust tests, 489 s wall, 5262 s CPU`.
  - Change line: `suite: this change against fd3e9a6b3: +69 -103 test() calls, 5 new CLI/host spawn site(s), 5 without a reason`. The five spawn sites are moved or merged CLI calls (three in the merged `return --timeout` refusals, the one `reject` CLI wiring proof, and the npm-channel refusal in `fgctl-init`). Each now carries a `// boundary:` reason, added after the run as comments only.
- **Reds against the branch point.** The branch-point run had 78 failures; this run has 74. The two runs ran on different bases and under different load, so they are compared by file:
  - Every failing test in a file this plan changed, and in every file that uses the changed fixture `test/rust-host/fgctl-init-fixture.mjs`, was run alone after the full run, and each file passed. The results were `fgctl-init` 8/0, `closing-block` 7/0, `fgctl-init-download` 6/0, `fgctl-init-download-sources` 3/0, `fgctl-upgrade` 19/0, `fgctl-stage` 14/0, `fgctl-uninstall` 1/0, `fgctl-init-activation` 3/0 and `fgctl-init-preflight-tail` 3/0.
  - `test/runner/spawn-worker.test.mjs` "idleTimeoutMs kills a worker that went silent…" also fails on the untouched branch point under load: its 12 s wall-clock bound is a known load red. The bound is not loosened.
  - Files this plan did not touch that failed in the full run were also run alone; see "Reds outside the plan" below.
- **cargo test --workspace --no-fail-fast:** see "Rust" below.
- **test-affected:** each phase ran `node scripts/test-affected.mjs plan --base origin/main --json`. Only test files changed, so no source file lost its covering test.

## Per file (CPU s, per-file CPU incl. waited children, branch-point run B → merged full run)

| File | Phase | Before | After | Result |
|---|---|---:|---:|---|
| test/cli/fgos-return.test.mjs | 4d | 146.4 | 91.8 | fixtures planted in-process, 57 → 53 tests; verb has no seam |
| test/rust-host/fgctl-init.test.mjs | 4b | 122.7 | 53.2 | one shared init, 10 → 8 tests |
| test/e2e/runner-loop.test.mjs | 4c | 107.5 | 87.2 | repeated cases merged into owners |
| test/rust-host/closing-block.test.mjs | 4b | 94.6 | 318.9 | shared init, 8 → 7; cost swings with load (95-379 s), see named debt |
| test/rust-host/fgctl-init-preflight-tail.test.mjs | 4b | 77.7 | 42.5 | 6 → 3 tests |
| test/direct/fgos-merge.test.mjs | 4d | 74.4 | 65.2 | took 3 `reject` cases from the CLI file |
| test/architecture.test.mjs | 4d | 72.0 | 20.9 | door check splits each file once, tests before `matchAll` |
| test/workflow/playbook-observable-order.test.mjs | 4c | 67.2 | 68.1 | nothing honest to cut (serial playbooks in a shared helper) |
| test/rust-host/fgctl-init-activation.test.mjs | 4b | 65.5 | 50.8 | 6 → 3 tests |
| test/runner/loop-rununit.test.mjs | 4c | 64.5 | 62.3 | merged |
| test/runner/loop.test.mjs | 4c | 64.2 | 52.1 | merged |
| test/runner/fanout-batch-runner-commit.test.mjs | 4c | 63.4 | 45.6 | merged |
| test/runner/spawn-worker.test.mjs | 4c | 60.4 | 43.8 | one worker instead of three in one case; no busy-wait |
| test/cli/fgos-claim.test.mjs | 4d | 59.9 | 40.5 | fixtures planted in-process; verb has no seam |
| test/rust-host/fgctl-init-download.test.mjs | 4b | 59.8 | 71.3 | 7 → 6 tests; alone 180 → 159 s with runner overhead; full-run value is load noise |
| test/cli/fgos-post-merge.test.mjs | 4d | 58.2 | 20.4 | 17 → 14 tests |
| test/workflow/advisory-m-contracts.test.mjs | 4c | 57.8 | 59.4 | nothing honest to cut (two runs in one process share state) |
| test/runner/operation-choice.test.mjs | 4c | 57.7 | 42.8 | merged; enumeration kept |
| test/rust-host/release-tree.test.mjs | 4b | 57.0 | 60.8 | nothing honest to cut (one shared release already) |
| test/runner/loop/loop-verify-retry-breaker.test.mjs | 4c | 56.6 | 54.9 | merged (alone 48.6 → 39.3 s) |
| test/intake/plan.test.mjs (F14c) | 4d | 52.1 | 49.6 | nothing honest to cut: cost is the product's store writes; ids collide across cases |

The phase reports hold the alone measurements, each retired test with its owner, the regression witnesses moved into their owners (`fbecde3a58`, `b307b637ce`, `7f0de2513b`) and the mutation checks: [4b](p4b-rust-host.md), [4c](p4c-runner-e2e-workflow.md), [4d](p4d-cli-direct.md).

Files outside the top 20 that grew in the merged run are the load-sensitive ones: `test/scripts/run-tests.test.mjs` (+115 s), `test/rust-host/fgctl-upgrade.test.mjs` (+100 s). The second shares the 4b fixture; it passes alone 19/0, and its cost swings the way `closing-block`'s does. Whole-suite CPU fell 5340 → 5262 s; the cut in the top 20 is offset by those swings.

## Baseline

`test/suite-baseline.json` rewritten with `node scripts/test-proof-inventory.mjs --write-baseline --wall-seconds 489` from the closing full run on `ed647417c8`: 505 files, 6093 `test()` calls, 6178 Rust tests, 489 s wall, 5262 s CPU, 0 known clones. Before the push the branch was rebased once more, onto `origin/main` `b0a38b6031`. Those ten commits change docs, plans, a changelog entry and `test/cli/subcommand-flag-drift.test.mjs`, and no product code, so the measured tree `ed647417c8` is now `e53ae599f2`. The baseline keeps the SHA that was measured.

## Acceptance criteria

1. [core] Fresh profile with the top 20 and the load: done, [p4a-profile.md](p4a-profile.md).
2. [core] Each top-20 file is extracted or reported: done. The tables above and the phase reports give every file; the no-seam verbs are listed in 4d with their `bin/fgos.mjs` lines.
3. [core] Every retired test names its owner; fix-commit witnesses moved into their owners: done in each phase report.
4. [core] No new red against the branch point: met for this plan's own change. Every red in a changed file, or in a file of the changed fixture, passes alone; the rest are load or trunk reds listed below. The host step `fgos release check --worktree` itself is left to the land machine, because it needs a lead head session.
5. [core] Baseline rewritten from the closing full run with `wallSeconds`: done.
6. [debt-ok] `closing-block` below 120 s CPU: met at the branch point and alone (about 65 s in profile terms after 4b), not in the merged full run (319 s under load). The remainder is named debt.
7. [debt-ok] DQ1 (b) asked: `q-ytrch7mqcy`. Owner answered A on 2026-12-12: no pairwise generator; speed comes from the product-cost rows (`p-eiwz6yypdg`, `fgctl init` cost, `p-5ltd7wkj7v`, one release per suite run).

## Named debt

- **closing-block cost swings with load.** 95 s to 379 s CPU in full runs; what remains is the cost of `fgctl init` itself plus the intermittent case of backlog `p-5ltd7wkj7v`. 4b did not reproduce that flake in 7 runs. Owner: the `p-5ltd7wkj7v` row (distribution).
- **Work verb use cases.** `add` (`bin/fgos.mjs:829`), `submit` (948), `cleanup` (1167), `take` (2564) and `return` (2734) have no use-case function, so their CLI cases cannot move down. Asked of the secretary with `fgos supervisor raise --kind coordination-help`, event `d3a6efb9f96baafd`.
- **spawn-worker idle-timeout wall bound.** Red under load at the branch point and after; proving the idle kill without a wall-clock bound needs a product hook. Not in this plan's frame (no flaky repair outside a file being rewritten beyond what 4c did).

## Ideas, not done (each needs the owner's choice)

- **Build the release once per suite run instead of once per file.** Today every `rust-host` file builds its own release. Evidence: 4b measured about 59 s of fixed runner overhead per single-file run, and about 150 s CPU per suite. This needs a change in `scripts/run-tests.mjs` or a shared helper, which is outside this plan's footprint.
- **Run the playbooks side by side.** The playbooks in `test/helpers/playbook-observable-order.mjs` run one after another. They can run side by side only after the process-wide state found in `advisory-m-contracts` is fixed (friction `workflow-concurrent-start-in-one-process`).
- **A batch event plant for `test/intake/plan.test.mjs`.** 4d estimates it saves little.

## Reds outside the plan

The files this plan did not touch that failed in the closing full run were run alone afterwards on the same tree:

- These pass alone, so they are load reds: `e2e/root-file-guard-hook` 14/0, `git/native-load` 15/0, `scripts/doc-health` 12/0, `scripts/prepare-release` 14/0, `setup/checks` 19/0, `scripts/plan-contract-check` 62/0 (28 reds in the full run), and `runner/spawn-worker` 17/0.
- These fail alone too, because `/tmp` is full (EDQUOT, errno 122; `/tmp` is a tmpfs with a per-user quota and held 9.5 GB, mostly other sessions' leftovers): `distribution/native-addon` 2 reds and `scripts/mailbox-live-confined` 7 reds. Neither file imports a helper or fixture this plan changed. This is machine state, not code.

## Rust

`cargo test --workspace --no-fail-fast` on the merged tree: 5836 passed, 6 failed. This plan changes no Rust file, so none of the six comes from it.

- **`fgos-component-authority` `model_checks` `every_top_level_package_contract_file_and_every_prose_contract_has_exactly_one_row`:** contract file `packages/work-item/contracts/backlog-door.v1.json` has no row in the authority model. This is trunk red on `origin/main` `fd3e9a6b3a`, likely from plan 261125-2137 phase 9. It was raised with `fgos supervisor raise --kind coordination-help --reason "trunk red: ..."`, event `79d0308a36e31f5e`.
- **`fgos-mailbox` `verbs`, 5 tests:** `Disk quota exceeded` on `/tmp`. Same machine state as above.

## Frictions recorded

- `linked-worktree-missing-tracked-fgos-config`: a worktree made by `fgos worktree create` has the 34 tracked `.fgos` files skip-worktree and absent. The suite's host then answers `authority: inactive`, and 29 door tests fail. The workaround was to write each file from HEAD.
- `friction-subject-kind-plan-refused`: the friction rule gives `--subject plan:<dir>` as an example, but the host accepts only run, session, executor, case and work.
- 4c `workflow-concurrent-start-in-one-process`; 4d `shared-cargo-target-rebuild-per-worktree`, `run-tests-no-cpu-profile-of-test-file`. 4b listed two in its report: a fresh worktree builds the release on its first run, and a single-file run carries about 59 s of overhead.
