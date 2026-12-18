# Phase 5 integration report

Produced on the plan branch `macos-node-suite-portable/plan`. Step 1 was first attempted in the confined producer
seat of run `unit-run-1797571915445-74aff49f` (HEAD `72453014ce`), which has a read-only git administrative
directory; the refresh was then performed by the runner and re-measured from run
`unit-run-1797573472003-985ec8f2` on HEAD `db7c270d97` ("chore(sync): merge origin/main").

**Read this first: the pre-land verification is incomplete.** Step 1 (refresh against the target) is done, as a merge
with no conflicts — see below. Steps that still need a seat with git write access and a writable fgos state root are
`verify.regenerate.run` on the merged tree (step 2), `fgos coding verify --base origin/main` (step 3) and
`fgos release check --worktree` (criterion 6); this seat has `/` and
`.git/worktrees/<this worktree>` mounted `ro`, so `git fetch`, `git rebase`, `git hash-object -w` and
`git merge-tree --write-tree` all answer `error: unable to create temporary file: Read-only file system`. Criterion
evidence for criteria 1, 3, 4 and 5 is below; criteria 2 and 6 stay with the lead.

## Step 1 — refresh against the target: done as a merge, no conflicts to resolve

**The merged origin/main commit is `e8c602d1d15c14de8ffa55f3fd4f65bc8e07d91a`** ("chore(backlog): checkpoint 11
files"), which is also the local `refs/remotes/origin/main`. The refresh was a **merge**, not a rebase:

```
commit db7c270d97ee5aaf8c06908841fe68b2df6b0ad6
parents 72453014ce53bd364a1eed088f1bcac101d5ac05 e8c602d1d15c14de8ffa55f3fd4f65bc8e07d91a
        (plan branch: "chore(sync): merge macos-node-suite-portable/p04")  (origin/main)
subject chore(sync): merge origin/main
93 files changed, 3195 insertions(+), 291 deletions(-)   (vs the branch tip)
```

**Conflicts: none — nothing was resolved by hand, and no whole-file generated file had to be taken from either
side.** Four independent read-only checks say the merge is a pure union of the two sides:

- `git ls-files -u` lists no unmerged entry, there is no `MERGE_HEAD`, and the merge commit has exactly two parents —
  the merge ran to completion and was committed.
- The two sides changed **disjoint path sets** since merge base `9035753703`: the branch 55 paths, `origin/main` 93
  paths, intersection empty. Git therefore had no path to conflict on.
- `git diff --name-only e8c602d1d1 db7c270d97` is exactly the branch's 55 paths, and
  `git diff --name-only 72453014ce db7c270d97` is exactly `origin/main`'s 93 paths. The merged tree is `origin/main`
  plus the branch delta: nothing of `origin/main` was dropped and nothing of the branch was overwritten.
- `.github/workflows/ci.yml` is **not** among the merge's changes, so the branch's version — the subject of
  criterion 1 — stands unchanged, and every file this plan wrote is untouched by the merge. That is why the pre-merge
  criterion evidence below still holds on the merged tree, and the 21 censused files `origin/main` brought in are the
  only thing that needs a fresh regeneration (see Step 2).

Two things the merge did **not** clear, both carried over from the previous seat and both left alone here:

| file (working tree vs HEAD `db7c270d97`) | state | what has to happen |
|---|---|---|
| `AGENTS.md` (−9 lines: the whole `### Outside tools` block) | regeneration artifact of `npm run build:skills` in a worktree where `.fgos/instructions/outside/` is absent | must **not** be committed; restore it with `git checkout -- AGENTS.md` before the land. Outside this unit's write scope, so not touched. |
| `packages/git/contracts/mutation-census.v1.json` | legitimate in intent, but **now stale**: `origin/main` and the branch tip carry the same `payloadDigest` `4ec3d21d8d41`, so `origin/main`'s own census never absorbed its 21 changed-and-censused files (`apps/fgos/src/wiring/observe_query.rs`, `packages/session-host/rust/src/permissions.rs`, …). Every one of those 21 digests in the working tree's census is the pre-merge value. | re-run `node scripts/git-one-door-scan.mjs --root . --write-census` **on the merged tree** (Step 2) rather than committing the current file. Outside this unit's write scope. |

### 1a. `node scripts/plan-contract-check.mjs …`

The argv the brief gives is not one the script accepts — it takes `--plan <dir>`/`--all`, not plan and phase file
paths (see `scripts/plan-contract-check.mjs` lines 8-11), so it answers a usage error:

```
$ node scripts/plan-contract-check.mjs plans/261217-2011-macos-node-suite-portable/plan.md plans/261217-2011-macos-node-suite-portable/phase-*.md
plan-contract-check: unknown argument plans/261217-2011-macos-node-suite-portable/plan.md
exit 2   (usage)
```

Run in the form the script documents, on the merged tree, it passes:

```
$ node scripts/plan-contract-check.mjs --plan plans/261217-2011-macos-node-suite-portable
WARN 261217-2011-macos-node-suite-portable: footprint overlaps another active plan 261217-2007-macos-git-wal-port on .github/workflows/ci.yml, docs/platform/packaging-distribution/spec.md
WARN 261217-2011-macos-node-suite-portable: footprint overlaps another active plan 261217-2009-macos-event-store-native-file-identity on .github/workflows/ci.yml, docs/platform/packaging-distribution/spec.md
ok 261217-2011-macos-node-suite-portable
exit 0
```

The two warnings are cross-plan footprint overlaps, which the script keeps warnings by design
(`.github/workflows/ci.yml` and `docs/platform/packaging-distribution/spec.md` are shared with two sibling macOS
plans); neither is a contract error.

### 1b. `node scripts/run-tests.mjs …` on the merged tree

```
$ node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/repo/ci-workflow-advisory-legs.test.mjs test/helpers/macos-gaps.test.mjs
1..17
# tests 17
# suites 0
# pass 17
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 141839.913379
exit 0
```

17 of 17 pass, nothing skipped. The three files are criterion 1's own proof (`test/distribution/native-addon.test.mjs`
cases 1-11, including `a host with no published release still gets a native addon component named for itself`, and
both advisory-leg cases from `test/repo/ci-workflow-advisory-legs.test.mjs`) and criterion 5's helper proof
(`test/helpers/macos-gaps.test.mjs`, cases 12-15: reason names cause and backlog row on darwin, `false` off macOS,
throws on an unknown gap name, `false` on darwin when an entry is removed). This run re-measures both criteria on the
merged tree and they agree with the pre-merge measurements below.

## Step 1 history — the first attempt, refused by a read-only seat

Kept because it is the reason the refresh was a merge done by the runner and not a rebase by this unit. In
`unit-run-1797571915445-74aff49f` (HEAD `72453014ce`) the rebase could not run at all:

```
$ git fetch origin
error: cannot open '/home/vantt/projects/forgent/.git/worktrees/261217-2011-macos-node-suite-portable-plan/FETCH_HEAD': Read-only file system

$ git rebase origin/main
error: could not create temporary /home/vantt/projects/forgent/.git/worktrees/261217-2011-macos-node-suite-portable-plan/rebase-merge: Read-only file system
```

At that time `origin/main` was `c0d3ec1f4f43778f86475d6f97749b80722163b3` and the branch was 9 commits ahead of it
and 25 behind; by the time the runner merged, `origin/main` had moved on to `e8c602d1d1`. The same `ro` mount still
refuses `git hash-object -w` and `git merge-tree --write-tree` in this seat, so every claim above is a read of the
committed objects, not a git write.

## Step 2 — `verify.regenerate.run`: must be re-run on the merged tree

What the previous seat measured on the pre-merge tree (`72453014ce`) is below and still useful for its verdict on
the two files it produced, but **both files it left in the working tree are stale now**: `AGENTS.md` for the reason
in Step 1, and the census because 21 digests from `origin/main` are older than the files that carry them. Re-run this
on the merged tree and commit only the census side of it:

The command read from `.fgos/config.yaml` (`verify.regenerate.run`):

```
cargo fmt --all && npm run build:skills && node scripts/git-one-door-scan.mjs --root . --write-census && fgos coding authority render
```

It ran to the end, exit 0, and left two modified files:

| file | change | verdict |
|---|---|---|
| `packages/git/contracts/mutation-census.v1.json` | new `payloadDigest`; new entry `packages/process/rust/tests/macos_scan.rs`; updated hashes for `packages/execution/node-addon/src/single_load.rs`, `packages/process/rust/src/platform/macos.rs`, `packages/process/rust/tests/all.rs`, `scripts/lib/release-artifact.mjs`, `scripts/run-rust-dev-host.mjs` | **legitimate** — it names the tested files this plan added or changed that the phases never re-censused. It must be committed with the land. |
| `AGENTS.md` | the whole `### Outside tools` block is deleted (9 lines) | **artifact, must not be committed** — `npm run build:skills` regenerated the projection from a worktree where `.fgos/instructions/` holds only `effective/`; `outside/` is a skip-worktree path and is absent here. Committing it deletes six standing instruction lines from the repo. |

`fgos coding authority render` wrote nothing (`"written": []`, `"skipped": []`) and answered normally, so the
generated views and the effective-rules file are already current on this branch.

`AGENTS.md` is outside this unit's write scope, so it was left dirty and named in the result claim instead of being
restored. Restore it with `git checkout -- AGENTS.md` (or `git checkout HEAD -- AGENTS.md`) before committing
anything in this worktree.

## Step 3 — `fgos coding verify --base origin/main`: not run

Not run, deliberately: the task's own rule says to stop before it when regeneration changed files, and the tree is
dirty (`AGENTS.md`, `mutation-census.v1.json`). It would also not have produced usable evidence here —
`fgos coding verify` writes its evidence under the main checkout's `.fgos/runtime/coding/verify/`, which is on the
read-only root mount in this seat.

## Criteria

The merge in Step 1 changed none of this plan's files (the branch delta's 55 paths and `origin/main`'s 93 paths are
disjoint, so the branch's versions of every one of them stand), so the measurements below, taken at `72453014ce`,
still describe the merged tree. Criterion 1 and criterion 5's helper proof were additionally re-measured on
`db7c270d97` in Step 1b — 17 of 17 green, nothing skipped — and the `ci.yml` line numbers quoted under criterion 1
were re-read on the merged tree and are unchanged.

### 1. The macOS leg can reach `npm test` — evidence

`.github/workflows/ci.yml`, job `cross-os-macos` (`name: cross-os (macos-latest)`, lines 374-375):

- `cargo test` excludes `fgos-workflow` and `fgos-coding`: the crate list at line 433 ends
  `… fgos-observe fgos-workflow fgos-coding; do`, each turned into `--exclude "$crate"` at line 434.
- step time limits: job `timeout-minutes: 60` (line 381), `cargo test` step `timeout-minutes: 25` (line 428),
  `npm test` step `timeout-minutes: 30` (line 442).
- `FGOS_FULL_SUITE_QUEUE: 'off'` under the `npm test` step's `env` (line 448).

```
$ node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/repo/ci-workflow-advisory-legs.test.mjs
# tests 13
# pass 13
# fail 0
# cancelled 0
# skipped 0
# todo 0
```

All 13 cases pass, including the one the criterion names: `a host with no published release still gets a native
addon component named for itself` (`test/distribution/native-addon.test.mjs:122`), and the two advisory-leg cases
(`a cross-OS leg of the CI workflow can fail without failing the run or gating another job`, `the advisory-leg
check reports a leg that blocks the run or gates another job`).

### 2. The macOS process scan on a real Mac — pending (lead)

Read from the `crates (macos-latest)` job of the `holder-lock-cross-platform` workflow on the pushed plan branch.

### 3. `fgos-process` builds for Darwin and its tests pass on Linux — evidence

```
$ cargo clean -p fgos-process --target aarch64-apple-darwin
     Removed 121 files, 12.9MiB total
$ cargo check -p fgos-process --tests --target aarch64-apple-darwin
    Checking fgos-process v0.2.0 (…/packages/process/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.26s
```

The clean makes this a real compile of the Darwin target, not a cache hit.

```
$ cargo test -p fgos-process
unittests src/lib.rs             83 passed; 0 failed
tests/all.rs                     50 passed; 0 failed
tests/spawn_mapped.rs            11 passed; 0 failed
tests/containment_windows.rs      0 tests
tests/windows_job_domain.rs       0 tests
tests/windows_scan.rs             0 tests
tests/windows_spawn.rs            0 tests
Doc-tests fgos_process            0 tests
```

144 passed, 0 failed.

### 4. The six fixture tests pass on Linux and `--transform` is gone — evidence, one red

```
$ node scripts/run-tests.mjs test/git/inspect.test.mjs test/install/install-ps1.test.mjs \
    test/install/install-sh.test.mjs test/scripts/fgos-shell-integration.test.mjs \
    test/scripts/test-dep-recorder.test.mjs test/rust-host/release-tree.test.mjs
# tests 51
# pass 50
# fail 1
# cancelled 0
# skipped 0
```

The five phase-3 files are green (all of `install.sh e2e installer suite`, `install.sh safety and shape`,
`install.ps1 source contract`, the 15 `fgos` shell-integration cases, `the recorder writes the repository files a
test process loads…`, and both `Inspect marshals…` cases). `install.ps1 e2e installer suite` reports
`# SKIP no PowerShell on this machine`, which is the case's own precondition, not a macOS gap.

The one red is **not this plan's**, and it is a property of this seat, not of the branch:

```
not ok 10 - R3: Staged release tree runs P02 harness from outside checkout with cleaned PATH/NODE_PATH
  location: …/test/rust-host/release-tree.test.mjs:214:1
  failureType: 'testCodeFailure'
  error: Staged binary harness run had 6 failures: [{"caseId":"coverage-dir-flag-override", …}]
  6 !== 0
```

Every one of the 6 cases failed the same way, with `exitCode: 1` and
`{"ok":false,"code":"request-socket-unavailable","detail":"FGOS_HEAD_REQUEST_SOCKET is not set: this session has no
request socket"}`. The release ships no Node, so the staged `bin/fgos` relays a Node-backed verb to the head over
`FGOS_HEAD_REQUEST_SOCKET`; a confined dispatch seat has no request socket, so the staged binary refuses before it
does any work. The plan's only change to that file is the `{ skip: macosGap('event-store') }` tag on this very test
(which does nothing on Linux) plus `assert.deepEqual(manifest.target, manifestTargetForHost())`; phase 4's own
before/after measurement on this tree recorded 44 pre-existing failures of the same confinement family
(`reports/gap-tags.md`, "Skipped tests on Linux (before vs after)"). It belongs to the seat and is expected to pass
in the land gate, which runs inside a head.

Second half of the criterion:

```
$ grep -rn -e '--transform' test/install
$ echo $?
1
```

No match anywhere under `test/install`.

### 5. Every gap-tagged test carries `macosGap(...)` and no other test does — evidence

[`reports/gap-tags.md`](gap-tags.md) pairs each baseline entry with its tag: 132 tagged of 132 baseline failures —
git-wal 95/95, event-store 14/14, git-wal + event-store 3/3, lock-driver 5/5, confinement 15/15, plus the one
`fixture (phase 4)` entry fixed directly at `test/rust-host/release-tree.test.mjs:121` rather than skipped. 34 test
files import the helper. The same report records the Linux before/after skip count the criterion asks for: 3 skipped
of 235 tests at branch point `9035753703`, 3 skipped of 239 tests after the phase-4 edits (the same three cases,
`0` skipped in `test/helpers/macos-gaps.test.mjs`). The helper's own four cases
(`test/helpers/macos-gaps.test.mjs`: reason names cause and row on darwin; `false` off macOS; throws on an unknown
gap name even off macOS; `false` on darwin when an entry is removed) passed in the phase-4 run.

### 6. `fgos release check --worktree <plan worktree>` — pending (lead)

### 7. Live proof on `main`'s first macOS run — pending (lead, named follow-up)

## What the lead still has to run, in order

1. ~~Refresh against the target.~~ **Done**: the runner merged `origin/main` (`e8c602d1d1`) into the branch as
   `db7c270d97`, no conflicts (Step 1). Do not rebase it now — that would replay the 55 branch commits onto the
   merge.
2. `cargo fmt --all && npm run build:skills && node scripts/git-one-door-scan.mjs --root . --write-census && fgos coding authority render`,
   on the merged tree, keeping the census change and **discarding the `AGENTS.md` change** if
   `.fgos/instructions/outside/` is absent there too; commit what changed.
3. `node scripts/plan-contract-check.mjs --plan plans/261217-2011-macos-node-suite-portable` (the file-path form in
the brief is refused as a usage error; see Step 1a).
4. `fgos coding verify --base origin/main` on the committed tree.
5. `fgos release check --worktree <plan-branch worktree>` (criterion 6).
6. Then `fgos land macos-node-suite-portable/plan`.

## Step 1 again and step 2 (refresh 2)

A second refresh against `origin/main`, measured in the confined producer seat of run
`unit-run-1797578752094-0524f973` on HEAD `22a953ffa9145c9a12387b527a52782ec8450ec4`. This seat also has no git write
access to the administrative directory, so the merge itself was again done by the runner and this unit only read the
committed objects and re-measured the tree. Nothing below is a `git add` or a `git commit`; the two files this unit
left modified are named at the end.

### The merge

| fact | value |
|---|---|
| merged `origin/main` commit | `1f5c1277a659d66ad52452820e4c93154b31f332` — "chore: prepare v0.2.0-rc.43" |
| merge commit | `22a953ffa9145c9a12387b527a52782ec8450ec4` — "chore(sync): merge origin/main" |
| parents | `9978869e3ea2c63094d3c51217a10669d97f6b66` (branch tip, "docs(plan): record the origin/main merge result…") then `1f5c1277a6` (origin/main) |
| merge base | `e8c602d1d15c14de8ffa55f3fd4f65bc8e07d91a` — the same base the previous refresh (`db7c270d97`) used, and a real ancestor of the branch tip |
| main's delta vs the branch tip | 42 paths |
| the branch's delta vs `origin/main` | 56 paths |

**Conflicts: none.** `git ls-files -u` lists no unmerged entry, `git rev-parse -q --verify MERGE_HEAD` is empty, and the
merge commit has exactly two parents, so the merge ran to completion and was committed. Nothing was resolved by hand,
and the rule for `packages/git/contracts/mutation-census.v1.json` (take either side, it is regenerated next) did not
have to be used: that file was changed by `origin/main` alone, so git carried `origin/main`'s version in with no choice
to make, and step 2 below regenerates it on the merged tree anyway.

Two paths **were** changed by both sides since the merge base — `docs/platform/process/spec.md` and
`packages/process/rust/tests/all.rs` — but their hunks are disjoint, so git merged them without asking. Checked by
reading the merged files against each parent, because a silent auto-merge is the one case a clean `git status` cannot
prove by itself:

- `packages/process/rust/tests/all.rs` names **both** modules: `#[path = "macos_scan.rs"] mod macos_scan;` (this plan)
  and `#[path = "sweep.rs"] mod sweep;` (`origin/main`'s `ProcSweeper`). Against `origin/main` the merged file differs
  only by the `macos_scan` module; against the branch tip only by `sweep`.
- `docs/platform/process/spec.md` carries **both** additions: this plan's macOS `libproc`/`KERN_PROCARGS2` scan text in
  §5-§7 and `origin/main`'s new "**Directory sweep.**" bullet in §4. Against the branch tip the only difference is the
  sweep bullet; against `origin/main` only the macOS text.

`.github/workflows/ci.yml` is not in `origin/main`'s 42-path delta, so criterion 1's `ci.yml` stands unmerged-touched;
it *is* in the branch's own delta (56 paths), as before.

### `cargo fmt --all --check`

```
$ cargo fmt --all --check
(no output)
exit 0
```

Clean on the merged tree. Nothing was reformatted: this unit ran `--check` only, and no file outside the census was
touched (`git status` afterwards lists the census and nothing else).

### Census regeneration — stable on the second run

```
$ node scripts/git-one-door-scan.mjs --root . --write-census
0 undeclared site(s) {}; classes {"hook-read-context":25,"configured-binary":55,"rust-test":268,
"production-sandbox-probe":5,"argv-runner":38,"uncalled-wrapper":6,"standalone-skill-script":2,
"git-driver":1,"sandbox-door":2}; outside the declared product {...}
exit 0
```

Run 1 changed the census; run 2 changed nothing:

| | `payloadDigest` | md5 |
|---|---|---|
| committed in `22a953ffa9` (i.e. `origin/main`'s own file) | `fabdb0f8c7495cb4c6b491162139d4e48813106833dc871b7201fd510297a51a` | `694238456058c215c67a2406ee5534ce` |
| after run 1 | `2a497c5fd7d0fa9def7eeb134c2226ed1041ec3b14ff05c6e4fe169f9ed1475a` | `57214b803498c528ec1e706f4cd102f8` |
| after run 2 | `2a497c5fd7d0fa9def7eeb134c2226ed1041ec3b14ff05c6e4fe169f9ed1475a` | `57214b803498c528ec1e706f4cd102f8` |

`cmp -s` between the run-1 and run-2 file says **identical**, so the census is a fixed point of the scan on this tree —
re-running the regeneration is not going to keep moving it, and what lands is the settled value.

The change itself, `10 insertions(+), 9 deletions(-)`, is exactly the merge's own footprint plus the entry this plan's
phases never censused:

- `payloadDigest` recomputed;
- new entry `packages/process/rust/tests/macos_scan.rs`;
- new hashes for `packages/execution/node-addon/src/single_load.rs`, `packages/process/rust/src/platform/macos.rs`,
  `packages/process/rust/tests/all.rs`, `scripts/lib/release-artifact.mjs`, `scripts/run-rust-dev-host.mjs` (this
  plan's files) and `apps/fgos/tests/supervision_verbs.rs` (its two `Command::new` site lines move 2959 → 2971 because
  `origin/main` grew the file; both sites stay `rust-test` with the same unresolved binaries).

Site total is unchanged at 402, and the scan still answers **0 undeclared sites**: the merge added no unreviewed Git
write and removed none.

### 2a. `node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/repo/ci-workflow-advisory-legs.test.mjs test/helpers/macos-gaps.test.mjs`

```
1..17
# tests 17
# suites 0
# pass 17
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 250366.754982
exit 0
```

17 of 17 pass, nothing skipped — the same count and the same verdict as the first refresh, re-measured on
`22a953ffa9`. These are criterion 1's proof (`test/distribution/native-addon.test.mjs`, `test/repo/ci-workflow-advisory-legs.test.mjs`)
and criterion 5's helper proof (`test/helpers/macos-gaps.test.mjs`).

### 2b. `node scripts/plan-contract-check.mjs --plan plans/261217-2011-macos-node-suite-portable`

```
WARN 261217-2011-macos-node-suite-portable: footprint overlaps another active plan 261217-2007-macos-git-wal-port on .github/workflows/ci.yml, docs/platform/packaging-distribution/spec.md, packages/git/contracts/mutation-census.v1.json
WARN 261217-2011-macos-node-suite-portable: footprint overlaps another active plan 261217-2009-macos-event-store-native-file-identity on .github/workflows/ci.yml, docs/platform/packaging-distribution/spec.md
ok 261217-2011-macos-node-suite-portable
exit 0
```

`ok`, exit 0. The two warnings are the cross-plan footprint overlaps the script keeps as warnings by design; the only
difference from the first refresh is that `261217-2007-macos-git-wal-port`'s overlap now lists
`packages/git/contracts/mutation-census.v1.json` as well, because that plan started touching the census between the two
refreshes. Not a contract error.

### What this unit leaves modified, and what it did not touch

`AGENTS.md` is **not** modified: this unit never ran `npm run build:skills`, so the `### Outside tools` block is intact
and the `git show HEAD:AGENTS.md > AGENTS.md` restore in the brief was not needed. `git status --porcelain` at the end
lists exactly:

```
 M packages/git/contracts/mutation-census.v1.json
 M plans/261217-2011-macos-node-suite-portable/reports/integration.md
```

Both are inside this unit's write scope. No other tracked file is modified, nothing is staged, and no `git add` or
`git commit` was run — the runner commits them.

### Still with the lead

Unchanged by this refresh: `fgos coding verify --base origin/main` and `fgos release check --worktree` need a seat
with a writable fgos state root, and criteria 2 (the `macos-latest` job's `macos_scan` lines) and 7 (live proof on
`main`) are the lead's. Step 3 must run on the committed tree, i.e. after the census commit, not before.
