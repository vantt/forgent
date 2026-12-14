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

## `node scripts/test-affected.mjs plan` and `run`

`plan` prints which test files and which Rust crates your current changes
(committed since `main`, staged, unstaged and untracked) can affect, and why
each test was chosen. `run` runs exactly that set: the selected test files
through `scripts/run-tests.mjs`, then `cargo test -p` for the touched crates and
the crates whose tests link them. It takes about a second to plan, whatever the
size of the suite.

```sh
node scripts/test-affected.mjs plan
node scripts/test-affected.mjs run
```

The selection comes from a measured map, not a hand-written table: a full run
records, per test file, the repository paths its processes load, read, list and
start, and a change selects a test when it touches a path the test used or a
file that imports one through an import added since the map was recorded (an
import that existed then is already in the test's record). A change only under
a crate's `tests/`, `benches/` or `examples/` runs that crate's own
`cargo test -p` and selects no Node test through the crate. The map lives at `.fgos/runtime/test-deps.json` of the
main checkout. Build or rebuild it with `node scripts/test-affected.mjs refresh`,
which runs the whole suite once. Without a map, with a base that does not
resolve, or with no change against the base (a clean checkout of the trunk
tip), `plan` and `run` choose the whole suite and the whole workspace.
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
dependency whose cost in `test/suite-baseline.json` is at least 20 CPU seconds
is listed as deferred and runs in the full run on main (`refresh` or `npm test`).
A changed test file and a test the map has not seen always run. Pass
`--defer-over 0` to run them all.

When `run` goes red and the runner names at most 10 failing test files, it runs
those files once more, alone, with the same runner arguments. Green on that
second run counts as green: it prints `FLAKY: passed only on the second run`
with the file names and records them under `rerun.flaky` in the run's metrics
line, so a flaky test stays visible and gets fixed. A red run that names no file,
or more than 10, is not rerun.

Keep the map fresh without the 20-minute full run by adding `--record` to
`run`: it records dependencies for the node test files it runs and, after the
run, replaces the map entry of each file that passed. Failed files keep their old
entry, and the map's commit stays the last full run's. `refresh` also audits the
map it replaces: it prints how many failing files the old map would have skipped
(misses) and which files drifted onto a changed path, and appends the result to
`.fgos/runtime/test-affected-audit.jsonl` of the main checkout. Every `run`
appends a line to `.fgos/runtime/test-affected-runs.jsonl`; read them with:

```sh
node scripts/test-affected.mjs run --record
node scripts/test-affected.mjs report
```

**This is what the release check runs for a branch; it is not the check of
record.** `npm test` on `main` stays the check of record and regenerates the
map. A test the full run fails that the selection would have skipped is a miss
to fix in the map, not a reason to widen the check by hand.
