# Closing report: small stub fixtures for the native addon and dev host tests

The plan is on main as `20911ceeaa` (branch tip `2f0067aca8`). Both test files stage small stub bytes, and every core
criterion is met. macOS was not tested.

| Criterion | Evidence |
|---|---|
| 1. No copy of the real host; real addon only where it is loaded | `rg` on main shows three uses, all `built.addon` (lines 167, 349, 401 of the native addon file), at the load sites step 3 names |
| 2. Every behaviour still asserted | Code review against `base`. The `default` Cargo layout case owns the host's exit code and stderr behaviour, which three layout titles no longer name |
| 3. Three concurrent rounds, no limit raised | 12 of 12 and 9 of 9 in each round on the final content |
| 4. Bytes written | native addon at most 796208 blocks (0.41 GB), dev host at most 3130800 blocks (1.60 GB) |
| 5. Closing gate | `fgos release check`, ticket `c-17939-1797983389711`: `green` and `noNewRed` true, all four checks exit 0 |

Raw logs: `.fgos/assignments/unit-run-1797982178305-40dd920b/producer/1/runs/01/worker-output/outbox/`.

| Round | Native addon | Dev host | IO pressure `some avg10`, before and after |
|---|---|---|---|
| 1 | 11.28 s | 45.93 s | 14 and 31 % |
| 2 | 9.45 s | 56.18 s | 31 and 44 % |
| 3 | 10.93 s | 43.45 s | 44 and 51 % |

Also green: `architecture.test.mjs` 82 of 82, `help-routes.test.mjs` 8 of 8, affected tests 191 of 191.

## A failure on the way

The first set of three rounds, on `7e41e867cb` with IO pressure of 34 to 86 %, failed once: the concurrent dev host case read
`native-addon.json` before the launcher had written it. The case waited for `manifest.json` only, as it did at `base`. It now
waits for both files, and the rounds above ran after that fix. They ran under lower IO pressure than the failed set, so
the fix rests on the write order in the code as well as on the green rounds.

## Left over

- `no row`: a narrower window in the same case, read from the code and never reproduced.
- The step 8 change is for macOS and was checked by reading only.
- The land door ignores `--message` for a branch, so the landing commit has no body. The commit that lands this report
  names the owner of the exit code and stderr behaviour instead. Recorded as friction `land-branch-ignores-message`.
- Cases `wf-run-1797954795772-0f2cb31e` and `wf-run-1797978568600-4d3d1632` are still open; a lead may not close them.
- The land door removed the plan's worktree and branch.
