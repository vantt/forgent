# What recording costs a Node test run

Measured 2026-12-30 on the development machine (24 cores), busy with other verifies the whole time.

## Method

40 test files taken at even steps from the files of `test/suite-baseline.json` with 0.4 to 6 CPU seconds, without
the release-tree and `test/rust-host` files. `node scripts/run-tests.mjs <40 files>`, one warm-up run, then three
pairs: without and with `FGOS_TEST_DEP_RECORD_TO`. All seven runs were green.

## Result

| Pair | Wall without (s) | Wall with (s) | CPU without (s) | CPU with (s) | Load average (1 min) |
|---|---|---|---|---|---|
| 1 | 37.9 | 49.0 | 216.5 | 204.4 | 24 to 27 |
| 2 | 51.0 | 33.3 | 188.1 | 202.6 | 26 to 31 |
| 3 | 41.2 | 37.4 | 207.9 | 212.6 | 30 to 32 |
| Mean | 43.4 | 39.9 | 204.2 | 206.5 | |

The difference (CPU +2.3 s, about 1%) is far inside the spread between runs of the same kind (wall 33 to 51 s), so
on this load the cost of recording cannot be told apart from noise. The record file is 1.0 MB for the 40 files.

These runs used the recorder before its last change, which only notes less for `git` children.

## How often a test is reached by a root listing

From the map a full Node run wrote at the recorder's final form (174 test files with a list, 176 run):

| Entry | Tests | A change that now reaches them |
|---|---|---|
| `./` (lists the checkout root) | 23 (13%) | a file or directory added, removed or renamed at the root |
| `**/` (handed the whole checkout) | 24 (14%) | any change |

The 24 are mostly the `test/rust-host` release-tree tests and the whole-repository checks. They are selected by
every change under the new map; before, they were selected only by the files they loaded.

Before the recorder ignored `git --version` and `git config --global|--system`, every one of the 40 sampled files
listed the root, because each asks for the user's name and email.
