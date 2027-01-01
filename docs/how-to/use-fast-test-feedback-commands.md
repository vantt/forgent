# Use The Fast Test-Feedback Commands

`npm test` remains the full-suite Definition-of-Done command — nothing below replaces it.

## `npm run test:canary -- <file...>`

Runs an explicit list of test files first. If any fail, it stops there and
`npm test` never runs — useful for a fast first signal while iterating on a
known area. If the canary is green, it invokes the unchanged `npm test`
exactly once. A green canary is **never** completion proof by itself; only
the full-suite result that follows it is.

```sh
npm run test:canary -- test/state/store.test.mjs test/intake/plan.test.mjs
npm run test:canary -- --from-file /tmp/my-list.txt   # one path per line
```

Any flag-shaped argument (e.g. a reporter) applies only to the canary
sub-run, never to the full suite that follows.

## `fgos coding test plan` and `run`

`plan` prints which test files and which Rust crates your current changes
(committed since `main`, staged, unstaged and untracked) can affect, and why
each test was chosen. `run` runs exactly that set: the selected test files
through the project's declared runner (`verify.tests.node.run` in
`.fgos/config.yaml`; in this repository `node scripts/run-tests.mjs`), then
`cargo test -p` for the touched crates and the crates whose tests link them.
A project declares its runner, its test file globs (`verify.tests.node.files`),
its suite weights file (`verify.tests.node.weights`) and its built-artifact
table (`verify.tests.rust.artifacts`); the values are read from the main
checkout, so a branch never chooses its own test policy. Node test files with no
declared runner are refused (`node-runner-undeclared`), never a green empty run. It takes about a second to plan, whatever the
size of the suite.

```sh
fgos coding test plan
fgos coding test run
fgos coding test run --only node -- --test-name-pattern=parser   # runner arguments after --
```

The selection comes from what is known about each test, not from a
hand-written table. What a test read is recorded only by a run that asks with
`--record`, which the nightly full run does (the `nightly-full-suite` job of
`jobs:` runs `scripts/nightly-full-suite.mjs`, which passes the flag). Recording
traces every Rust test binary with strace and has every Node test process note
the paths it loads, reads, lists and starts, so it costs time and no other run
does it. The lists are kept in `.fgos/runtime/test-results.sqlite` (and, for
Node, the map `.fgos/runtime/test-deps.json`) of the main checkout.

A test is chosen when a list kept of it names a changed path, when it was last
red, or when its adapter's own rule reaches it:

- Rust: the crate graph. A change to `Cargo.lock` or to a file of no crate
  reaches the whole workspace, except that a crate whose lists all still hold
  is left out where the change cannot reach it (only links of the lock moved).
- Node: a test with no complete list always runs; a recorded one is chosen by
  what any list of it ever named.
- A declared adapter: a test with no complete list that still holds runs.

In Rust and in a declared adapter, only a list whose files and tools still match
can leave out a test that the adapter's rule would choose. A recording run gives
its seats and the machine-wide queue back before its traces are read. With a
base that does not resolve, or with no change against the base (a clean checkout
of the trunk
tip), `plan` and `run` choose the whole suite and the whole workspace.
One exception: the branch-point run of `fgos coding verify` has no change there,
so when it gets the failing names (`FGOS_TEST_ONLY_NAMES`) and the branch's
changed paths (`FGOS_VERIFY_CHANGED_FILES`), it plans from those paths.
A change inside a package root that is a Cargo workspace of its own (it holds
its own `Cargo.lock`, like `apps/fgos-gateway`) reaches no crate of the root
workspace. A test chosen because it imports a changed module is listed as
`imports a changed module`; only a test whose own file changed is listed as
`the test file itself changed`.
A release run names the commit the last release put in place in
`FGOS_RELEASE_BASE`, which `--base` defaults to (an explicit `--base` wins, else
`main`), so its checkout of the trunk tip is measured against what was released
and not against itself; with no release on record the base stays `main` and the
run is full.

Heavy tests are left out of the check: a test selected only through a
dependency whose cost in the weights file (`verify.tests.node.weights`) is at least 20 CPU seconds
is listed as deferred and runs in the full run on main (`refresh` or `npm test`).
A changed test file and a test the map has not seen always run. Pass
`--defer-over 0` to run them all.

When `run` goes red and the runner names at most 10 failing test files, it runs
those files once more, alone, with the same runner arguments. Green on that
second run counts as green: it prints `FLAKY: passed only on the second run`
with the file names and records them under `rerun.flaky` in the run's metrics
line, so a flaky test stays visible and gets fixed. A red run that names no file,
or more than 10, is not rerun.

The cargo run passes `--no-fail-fast`, so a red test binary does not stop the
rest: one red run shows every red binary, and the metrics line lists them under
`cargoFailedTargets` as the arguments cargo prints to rerun each one (such as
`-p fgos-coding --test all`). The list is empty when cargo went red before any
test ran (a compile error). A red cargo binary is not rerun. Dev and test
builds keep line tables only (`[profile.dev] debug = "line-tables-only"` in the
root `Cargo.toml`): a panic still names file and line, a debugger shows no
variable or type info, and the test binaries are about half the size. The cargo
run sets no profile of its own, so it shares its artifacts with plain `cargo`
builds in the same target dir.

A suite-sized job (at least 100 Node files, the whole Rust workspace, or at
least 6 crates) waits for the machine-wide `full-suite` queue and holds it across
the Node and cargo runs; a run started inside one that already holds it
(`FGOS_FULL_SUITE_QUEUE_HELD=1`) or with `FGOS_FULL_SUITE_QUEUE=off` takes no
lock. An interrupt is passed to the running child, which is waited for before
the queue is released.

The same queue caps how many cargo builds fgOS starts on the machine at once:
three by default (`verify.machine.compilesAtOnce`), the suite-sized job's plus
the build seats beside it (`full-suite-1.lock` and `full-suite-2.lock` next to
the queue lock). The cargo child of a smaller run takes a free build seat for
exactly its own build. When all are held it prints `waiting for a build slot,
2 running (pid ...)`, and after 10 minutes without a seat
(`verify.machine.compileSeatWaitSeconds`) it builds without one and says so, so a
seat that never frees cannot stop every build. A holder that dies frees its seat
at once. Every cargo child builds with `CARGO_BUILD_JOBS` set to the machine's
cores divided by that number, so the builds the queue admits together use about
the machine's cores. The command, the release check and the `tests` check of
`fgos coding verify` all reach cargo through this one run, so all are capped; a
`cargo` an agent types in its own shell is not. The metrics line records the
seat wait (`cargoSlotWaitSeconds`) and the machine's 1-minute load when the
cargo child started and ended (`cargoLoad1m`).

The number of tests running at once is capped too, for all runs on the machine
together: `verify.machine.testsAtOnce` test seats (default the cores), the locks
`test-seat-<k>.lock` under the machine's lock root. A run takes the free seats up
to its adapter's `parallel` (default three quarters of the ceiling; a value above
the ceiling is lowered and the run says so), after its build, and hands their
number to its runner: `--test-concurrency` for Node (memory sizing may only lower
it), `--test-threads` for nextest, `RUST_TEST_THREADS` for `cargo test`,
`{parallel}` for a declared adapter. With no seat free it waits and names the
holders. A long run works in batches of about five minutes of recorded test time
(20 units where none is recorded) and gives its seats back between two while
another run waits; a run that can only run everything is one batch. A run inside
another takes no seat and uses the number handed down in `FGOS_TEST_PARALLEL`;
`FGOS_FULL_SUITE_QUEUE=off` takes none; a run that cannot open the seats (a
sandbox) runs two tests at once and says so.

The local compile cache is chosen per check: a run asks for it with
`--compile-cache`, which the coding pack's `tests` check of `fgos coding verify`
does and a plain `fgos coding test run` does not. A project that overrides that
check in `verify.checks` adds the flag to get the cache. Install sccache 0.21.0
or later on PATH; `verify.compileCache: off` in the global config
(`~/.fgos/config.yaml`; the key is global-only) refuses it on this machine. The
cargo child then builds through sccache with `CARGO_INCREMENTAL=0` and
`SCCACHE_BASEDIRS` set to the checkout and the main checkout, so a second
worktree hits the units another one compiled. The cache lives in
`~/.cache/fgos/sccache` (user-only, at most `verify.machine.compileCacheGb`,
default 10, least recently used entries evicted), and its server listens on a
socket there and exits after 10 idle minutes. A missing or older sccache, or a
server that does not answer within 15 seconds, leaves the cache off for that run
and the run says why. The metrics line names the sccache version that served the
run (`cargoCompileCache`); the server is not a child of the run, so
`cargoCpuSeconds` of a cached run leaves out the compiles the server ran. Remove
the directory to drop the cache. `fgos doctor` row `compile-cache-tool` reports
the tool.

Renew the lists without waiting for the nightly run by adding `--record` to
`run` (recording in a Cargo workspace needs `verify.tests.rust.artifacts`, else
`artifacts-undeclared`): it records dependencies for the node test files it runs and, after the
run, replaces the map entry of each file that passed. Failed files keep their old
entry, and the map's commit stays the last full run's. `refresh` also audits the
map it replaces: it prints how many failing files the old map would have skipped
(misses) and which files drifted onto a changed path, and appends the result to
`.fgos/runtime/test-affected-audit.jsonl` of the main checkout. Every `run`
appends a line to `.fgos/runtime/test-affected-runs.jsonl`; read them with:

```sh
fgos coding test run --record
fgos coding test report
```

**This is what `fgos coding verify` and the release run; it is not the check of
record.** `npm test` on `main` stays the check of record and regenerates the
map. A test the full run fails that the selection would have skipped is a miss
to fix in the map, not a reason to widen the check by hand.

## `fgos coding verify`

The one command before a land. It runs the checks of one moment (`--moment
<name>`, default `land`) in the current worktree, each as a list of
words with no shell. The word `{base}` in a check becomes the merge base of the
branch and `--base` (default `FGOS_VERIFY_BASE`, then `FGOS_RELEASE_BASE`, else
`main`). Each check also gets `FGOS_VERIFY_BASE` (the merge base),
`FGOS_VERIFY_CHANGED_FILES` (a file of the changed paths) and
`FGOS_VERIFY_REPORT` (the caller's report when there is one); `fgos coding
verify` does not judge the reported test counts itself.

What is checked and when are two settings in `.fgos/config.yaml`:

```yaml
verify:
  checks:            # what: a name and a command
    - { name: fmt, run: [cargo, fmt, --all, --check] }
    - { name: tests, run: [fgos, coding, test, run, --base, "{base}"] }
  moments:           # when, in which order: groups of check names
    land: [[fmt], [tests]]
```

Every check of a group runs and all its reds are reported together. A red check
whose failing names are the whole of its failure runs again in a clean checkout
of the merge base, never in the branch's build directories. One verify at a time
keeps a warm cache for that run (`verify.branchPoint.cacheEnv`; dependencies are
kept); otherwise it is a cold build:

| At the merge base | Verdict | Effect |
|---|---|---|
| red, every failing test name of the branch run among its own | trunk red | does not fail the branch |
| green, or a failing name it does not have | new red | fails |
| red, and all or part of the failure names no failing test (such as a compile error), so it is not run there; or the checkout could not be made | not compared | fails |

The next group starts only when the group has no red that fails; the answer names each check
that did not start (`<name>: not started`, `notStarted` with `--json`).

The coding pack ships default checks and their order per language
(`domains/coding/checks.yaml`; Rust: `check`, `clippy`, `build`, `tests`, one
after the other; Node has none). What a project does not write follows them:

| `verify.moments.land` | `verify.checks` | What runs |
|---|---|---|
| absent | empty | the pack's checks in the pack's order |
| absent | a list | that list only, one after the other, stopping at the first red |
| `default` | a list | the pack's order; a check of the same name replaces the default's command |
| groups | empty or a list | the written groups; names resolve against the defaults, overridden by the list |

A moment other than `land` runs exactly its own written groups. A name
`verify.moments` does not write is refused `verify-moment-unknown`. A moment
that names a check nobody declares is refused `settings-invalid`. The
answer warns (`warning:`, `warnings` with `--json`) when a declared check does
not run, and when a written moment leaves out a default check. In this
repository the first group is the plan contract, authority diff, format check
and citation drift, and the second `fgos coding test run`.

**Build directories.** Never point one `CARGO_TARGET_DIR` at two checkouts:
cargo judges freshness by file time and names a workspace crate the same in every
checkout, so a check can compile against the other tree's crate, and fail on code
its branch does not have or pass although its own code is wrong. fgOS gives a
linked worktree `<project>-worktrees/targets/<name>`, and its ticketed
`fgos coding verify` `targets/gate-<name>`; a value you export yourself in a
shell is not covered. The price is one cold build per directory (about 4 to 5
minutes for the whole workspace at load 30 to 67, measured 2026-12-29) and 20 to
22 GB of disk each; warm builds take the same time as in a shared directory.

```sh
fgos coding verify --base origin/main
fgos coding verify --base origin/main --json
```

It writes evidence for the tree it ran on: the tree, HEAD, the base and its
merge base, the digests of the check and test policy, and each check's exit and
time, at `.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest>.json`
of the main checkout. A run against another base or another policy never
replaces an earlier record of the same tree. It exits 0 when every check passed
or each red one is trunk red, and 1 otherwise, and refuses with exit 2 by code:
`verify-checks-undeclared`, `verify-base-unresolvable`, `verify-tree-dirty`
(commit first), `verify-tree-changed` (a check changed the tree; no evidence),
and `verify-nested` (a check started verify again).

## Evidence

- 2026-12-30 261229-1159-each-worktree-builds-in-its-own-cargo-directory: with one shared build directory, tree B after tree A compiled 0 crates and took A's artifacts as its own.
- 2026-12-30 261229-1159-each-worktree-builds-in-its-own-cargo-directory: per-worktree directories cost a cold build of 304 crates (220 to 305 s) and 20 to 22 GB each; warm builds unchanged.

Evidence for how failing names are read:

- 2026-12-29 261229-1405-verify-ignores-echoed-tap-lines: inside cargo output a `not ok` line without a `---` block is a test child's echo, not a failing name; naming it turned trunk red into new red.
- 2026-12-29 261229-1405-verify-ignores-echoed-tap-lines: another log writer can split a node `not ok` from its `---`; node's `# fail`/`# cancelled` counts above the named failures make the red not compared.
