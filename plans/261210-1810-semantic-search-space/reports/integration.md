# Integration report: semantic-search space (phase 6)

Date: 2026-12-15. Branch `plan/semantic-search-space`, branch point `e40cf6d761`, caught up with `origin/main` twice
(last merge `2c8fb8c36a`). Machine: fg-server. The branch is pushed for the land machine (fg-server2); nothing was
landed or released here, and no fgOS process verb (`fgos land`, `fgos release check`, `fgos supervisor raise`,
`fgos backlog`) was run, on the owner's instruction for this run.

## Outcome

All nine phases are on the branch. Criteria 1 to 10 (`core`) have evidence below. Criteria 11 and 12 (`debt-ok`) are
named debt. Criterion 13 (`debt-ok`) is met in part. The closing gate `fgos release check --worktree` and the land
are left to the land machine (section "For the land machine").

## How the run differed from the plan

- One worktree, not one per phase. The machine's shared cargo target grows about 12 GB per worktree path and the
  disk had 9 GB free at the start of wave 2, so phases 3, 4, 5 and 7 worked in the integration worktree on disjoint
  footprints with path-scoped commits. Step 1 of phase 6 (merging phase branches) therefore had nothing to merge.
- The branch was merged with `origin/main` during the work (owner instruction, 2026-12-15) instead of once at the
  end. Main gained commit `1de1c74f33` (rows search: a view recorded for another vault is rebuilt) in code this
  branch had moved; the behaviour now lives in the crate (see "Phase 4 step 7").
- Phase 6 edited files outside its footprint, each a one-line consequence of another phase:
  `packages/host-runtime/rust/src/catalog.rs` and `apps/fgos/src/wiring/search_space.rs` (the lifecycle verb runs
  under its own operation `search-space.lifecycle`, owned by semantic-search, instead of the row `doc.index`),
  `test/cli/subcommand-flag-drift.test.mjs` (verb list), `test/setup/instruction-projections.test.mjs` and
  `test/setup/skill-wrappers.test.mjs` (dead pack-file fixtures removed), `test/rust-host/vectors/envelope/version.json`
  (regenerated with `node test/rust-host/generate-vectors.mjs`), `docs/reading-map.md` (one line),
  `docs/platform/agent-context-engine/spec.md` (decision citation), the generated skill copies of `write-door.md`.

## Phase 4 step 7: a verbatim copy of an open row was not refused

Cause, proven: on main the rows mirror lies under `.fgos/`, which every fgOS project git-ignores, and the index
leaves out ignored files. The index was empty, so the search answered no hit for every row. It is not the suspected
race with the embedding worker.

| Code | Repository ignores `.fgos/` | Repository does not |
|---|---|---|
| main `cc638e3797`, real model, 60 real rows, three verbatim copies | 0 hits, 3 of 3 copies pass | score 1.0, refused |
| this branch, same probe, cold index and index built by an earlier process | score 1.0, refused | score 1.0, refused |

What the branch does about it:

- A mirror is its own ignore boundary (crate, since `c5b776332d`); owning proof
  `a_mirror_inside_a_git_repository_that_ignores_the_fgos_directory_still_returns_hits`.
- New store test `a_verbatim_copy_of_an_open_row_is_refused_on_a_new_index_and_on_one_built_before`, through the
  real wait.
- `Ask::Note` refuses with `SearchError::Incomplete` (`[index-incomplete]`) when the index does not hold the asked
  note with its vector, or holds failed chunks, instead of answering with no hits (found by the independent review;
  test `a_question_about_a_note_the_index_does_not_hold_is_refused_not_answered_with_no_hits`).
- The behaviour of `794ae351ed` moved into the crate: `open` starts an index over when its `owner.json` names
  another corpus root. Its test moved with it
  (`an_index_recorded_for_another_corpus_root_starts_over_instead_of_being_waited_on`); the store test of main could
  not move as written because no crate outside semantic-search may name the index path.

## Acceptance criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | `rg -n 'pkm-' --glob 'Cargo.toml' packages apps` names only `packages/semantic-search/rust/Cargo.toml`; architecture guards pass; the allow-list is deleted; the guard's own test seeds six violations and counts six |
| 2 | core | met | `rg -n 'SearchOptions\|SessionConfig\|wait_ready\|BUILD_WAIT\|SEARCH_WAIT' packages/documentation packages/agent-context-engine apps/fgos/src`: no output (exit 1) |
| 3 | core | met | recall gate below |
| 4 | core | met | `spaces.v1.json` declares `doc-locate`, `rules`, `rows` (and `authority`); `rg -n 'search-spaces\|graph_db\|search_db' packages/documentation packages/agent-context-engine apps/fgos/src`: no output |
| 5 | core | met | crate test `a query names exactly one space` (phase 2) |
| 6 | core | met | `fgos search-space status` lists the four spaces; `fgos doc index status` answers `doc: unknown subcommand "index"`; doctor registry holds `semantic-search-model`, `semantic-search-index`, `semantic-search-model-fetch` and no `doc-locate-*`; fragment `changelog.d/261210-semantic-search-space.md` |
| 7 | core | met | `rows_apply_their_own_threshold_not_the_rules_one`; proven in two halves because both declarations carry 0.93 and the file is compiled in (phase 4 report) |
| 8 | core | met | `rg -n 'tag = "v0\.' --glob 'Cargo.toml' packages apps`: four lines, all in the crate manifest, all `v0.9.0`; no daemon or watcher added |
| 9 | core | met | `reports/measure-authority-recall.md`: keep `p-peokivdmox` |
| 10 | core | met | spec exists, `Canonical: Yes`, section 13 "Lịch sử quyết định" with decisions 1 to 9; `rg -c semantic-search`: document-identity spec 8, ACE spec 9; model row updated in phase 8 |
| 11 | debt-ok | named debt | below |
| 12 | debt-ok | built, below its recall bar: named debt | below |
| 13 | debt-ok | met in part | section "Measured" |

`rg -n 'doc-locate-model-fetch|doc index' core domains src apps packages bin test scripts --glob '!**/history/**'`
shows only unrelated prose about the end-user doc index (`bin/fgos.mjs:2375`, `src/state/knowledge-registry.mjs:761`,
`src/report/enduser-index-generate.mjs`, `src/report/enduser-index.mjs`, `src/report/knowledge-resolver.mjs`,
`packages/component-authority/model/components.yaml:815,831`) and one line of the crate's own migration table
(`packages/semantic-search/rust/src/lib.rs:41`, which names the retired worker entry it replaced).

## Recall gate (criterion 3)

Integrated tree `33dc27d4c6`, debug host, model `multilingual-e5-small` from the machine folder, corpus = the
maintained documents of `977e3f9e` (692 files, `history/` and `verification/` left out).

| Gold | Baseline top 3 / top 10 | Pin alone (`519bdd47ac`) | Integrated tree | Result |
|---|---|---|---|---|
| `locate-gold-vi-en.yaml` (30 cases, 24 owned) | 91.7% / 95.8% | 91.67% / 95.83% | 91.67% / 95.83% | pass |
| right section first | 14 of 23 | 14 of 23 | 14 of 23 | equal |
| `locate-gold-short.yaml` (88 cases) | 67.0% / 92.0% | 67.05% / 92.05% | 67.05% / 92.05% | pass |

Index: 11,676 chunks, 0 failed, 672 notes, profile `fgos-docs@59e9974016ed`, `search.db` 99 MB, at
`.fgos/runtime/search-spaces/doc-locate/`. Commands, from the scratch project:

    fgos doc locate --draft "search index lifecycle" --json      # starts the worker, answers partial
    fgos search-space status --space doc-locate --wait 1800 --json
    fgos doc locate --eval <gold file> --json                    # once per gold file
    fgos search-space stop --space doc-locate

## Tests

Run alone, on the integrated tree:

| Command | Result |
|---|---|
| `cargo test -p fgos-semantic-search --features index,test-embedder` | 9 unit, 30 integration, pass |
| `cargo test -p fgos-documentation` | 21 + 5, pass |
| `cargo test -p fgos-agent-context-engine --features store` | 130, pass |
| `cargo test -p fgos-component-authority` | 60 + 67, pass |
| `cargo test -p fgos-distribution --lib` | 275, pass |
| `cargo test -p fgos-host-runtime catalog` | pass |
| `cargo test -p fgos` (phase 3 and phase 7 runs, before the last review fix) | pass: unit 703, `all` 273, `authority` 10, others green |
| `node --test test/architecture.test.mjs` | 91 pass; the 1 failure is `git-addon-unavailable` in the A4 guard when the file is run outside the runner (it passes inside the runner) |

`node scripts/test-affected.mjs run --base e40cf6d761` was run four times and **never came out green on this
machine; the remaining red is not classified against the branch point**. That classification is left to the closing
gate on the land machine.

| Run | Conditions | Node | Rust |
|---|---|---|---|
| 2 | host linked a stale `fgos-host-runtime`; machine load above 100; `/tmp` (tmpfs) at its quota | 66 of 3387 fail | stopped at `fgos` unit test `doctor::identity ... spawns_no_ssh_keygen` ("machine id missing") |
| 3 | fresh host, quiet machine, `/tmp` at its quota | 6 fail, 4 after the runner's rerun | stopped at `fgos-git` test `historical_ledger_over_admission_bound...` (`Disk quota exceeded`) |
| 4 | fresh host, `TMPDIR=/var/tmp/...` | 360 of 3175 fail (a temp root outside `/tmp` breaks many fixtures; not a usable setting) | stopped at `fgos` unit test `mailbox_body::a_body_is_read_from_the_senders_mirror...` |

Run 3 is the cleanest. Its four failures: `test/git/native-load.test.mjs` (copyfile error -122, the `/tmp` quota),
`test/git/land.test.mjs` ("the same destination stays excluded across consumer verification"),
`test/report/authoritative-match.test.mjs`, `test/holder-lock/facade-multiprocess.test.mjs` (a 2000 ms kill wait).
The first three passed when rerun alone with a disk-backed temp directory; the holder-lock one failed again while
the recall gate was indexing. None is in a file this branch changes. The Rust workspace was never run to its end:
each run stopped at the first failing binary, a different one each time and none in a crate this branch changes.
The 82 heavy Node files are deferred by the runner.

## Measured (criterion 13)

| Measure | Value | Source |
|---|---|---|
| `doc-locate`, index absent to ready, fgOS corpus of `977e3f9e` (692 documents, 11,676 chunks) | about 5 min on this machine (302 s wait after the worker had started); 99 MB | recall gate above |
| `rows`, index absent, 60 real rows plus the candidate, real model, debug build | about 4 to 5 s for the first answer; 3.8 s for a later process on a built index | probe of step 7 |
| `authority`, index absent to the first answer | 5.0 s, 13.7 s, 15.5 s (three runs under load); warm 0.77 s median | `reports/measure-authority-recall.md` |
| `rules`, first-query time | not measured | - |
| Does each linked worktree build its own index? | yes: the index lives under the checkout the call stands in; only the model folder is shared | `reports/measure-authority-recall.md` |
| `fgos` test binary size, base against branch | not measured (no base build was made, to spare the shared build cache) | - |

## Late verification on a disk-backed temp directory (2026-12-15, after the first push)

The user quota of `/tmp` (a tmpfs mounted with `usrquota`) was exhausted by another session's build directory, so
the last runs used `TMPDIR` on a real disk. That showed two things tmpfs had hidden.

### A session drop could hang for ever (fixed in the crate)

In `cargo test --workspace` under a machine load of about 160,
`store::a_path_that_is_not_a_unit_of_the_roots_is_refused` stood still for 28 minutes. Stacks taken from 32 parallel
copies of the `store::` tests under a debugger show the test thread in `pkm_core::search::engine::Engine::close`,
joining the worker thread, and the worker asleep in its idle loop. pkm v0.9.0 asks the worker to stop once for ten
seconds (`DEFAULT_STOP_WAIT`), ignores the outcome, and joins without a bound; a worker that reads the request late
(slow disk, loaded machine) never stops. `fgos-semantic-search` now closes the index of a `thread` space on a thread
of its own that repeats the stop request until the worker has stopped, and the drop waits for it at most 60 seconds
(`ClosingIndex` in `session.rs`).

Proof: 32 parallel copies of the 30 `store::` tests on disk all pass, slowest 112 s; before the change copies were
still inside the join after 400 s. No unit test owns this: it needs a worker that is slow to read its stop request,
which the crate cannot arrange without a test-only branch. The upstream defect (unbounded join in `Engine::close`)
is for the pkm repository.

### `two_adds_of_one_idea_at_once…` is red on disk, on trunk too

The test is in `apps/fgos/tests/backlog_add.rs`. With `TMPDIR` on tmpfs it passes in about 7.5 s on this branch and
7.6 s on `origin/main` (`658440f00c`); with `TMPDIR` on disk it fails on both with
`lock-busy … waited_ms=10000` in place of `near-duplicate`: one add, search included, takes longer than the ten
seconds the second add waits for the record lock. This is trunk red on slow storage, not caused by this branch and
not fixed here.

### Other results

- Full `cargo test -p fgos` on the tree before the third merge of `origin/main`, quiet machine, tmpfs: all green
  (unit 704, `all` 273, and every other test binary).
- `cargo test --workspace --no-fail-fast` with `TMPDIR` on disk, load up to 160, before the close fix: 45 binaries
  green when this was written, 5 red: `fgos` `all` (3 tests), `backlog_add` (1, above), `questions_verb` (3),
  `supervision_verbs` (5), all lock or event-seal timeouts, and the context-engine binary, killed while hung
  (above). The `fgos` reds were not re-run on the branch point; the same binaries were green in the quiet run.
- Third merge of `origin/main`: `135bb37eea`; the regenerate chain was run on the merged tree.

### Clean runs on `1872bd6e40` (2026-12-16, quiet machine, `/tmp` quota free again)

- `node scripts/test-affected.mjs run --base e40cf6d761`, Node part: 3404 tests, 3383 pass, 0 fail, 21 skipped.
  Its Rust part stops at the first red and stopped at `fgos-git`
  `a_prepare_that_fails_between_the_candidate_commit_and_the_chain_leaves_no_candidate` (`tests/land.rs`), which
  passed 2 of 2 times alone; the branch changes nothing in `fgos-git`.
- `cargo test --offline --workspace --no-fail-fast`: exit 0, 234 test binaries green, none red. That includes every
  binary that was red in the disk-backed run under load (`fgos` `all`, `backlog_add`, `questions_verb`,
  `supervision_verbs`, the context engine, `fgos-event-store`) and `fgos-git`.

These two runs supersede the "affected run" table above: on this machine the branch now has a clean affected Node
run and a clean whole-workspace Rust run.

## Named debt

1. **Criterion 11, rows threshold.** Measured on 72 labelled pairs over 110 real rows: no threshold separates
   duplicates from related-but-distinct rows (at 0.93: 12 of 20 duplicates refused, 10 of 42 distinct pairs refused;
   at 0.956: 8 of 20 and 0 of 42). The declaration keeps `0.93 | provisional`
   (`reports/measure-rows-threshold.md`). Two ways out, neither taken: refuse at about 0.956 and advise below; or
   score a narrower text (title and "Done when"), not measured. Backlog row: to be opened by the secretary.
2. **Criterion 12, authority recall.** `fgos authority locate` ranks components by meaning: component top 3 is 50.0%
   (text: 37.1%), top 10 is 61.4%. The phase bar of 62.9% needs three component rows above every contract and door
   row, which takes contract and door top 3 from 37.5% to 0; the merge was not bent to reach it
   (`reports/authority-space.md`). Row `p-peokivdmox` stays open.
3. **Criterion 13, two slots empty.** `rules` first-query time and the `fgos` test binary size were not measured.
4. **Review findings left open** (independent review of the whole branch diff, 2026-12-15; findings 1, 2, 4, 5 and 7
   were fixed in `063ff523d5`):
   - a question by note never returns a note the asked note links to (the engine leaves linked notes out), so a row
     or rule unit that links to its original is not compared with it;
   - two processes that open one space at the same moment, right after its pack or fixed profile changed, can both
     start the index over (no lock around the digest check).
   Both are written in the spec's "Known limits".
5. **`ensure_ready` takes its wait from the caller.** ACE keeps one 180 s bound (`READY_BOUND`); the crate offers no
   default.
6. **The `search-space` verb is partly native**, like `doc`: a bare or unknown sub-word reaches `bin/fgos.mjs`, which
   refuses it. Making it fully native needs an entry in `command-route-annotations.json`.

## For the land machine

1. Force a rebuild of `fgos-host-runtime` before trusting any host built in a target directory shared with another
   checkout. Here a host linked a stale copy of that crate (its catalog still held `doc.index`), and every
   `fgos search-space` call was refused `operation 'search-space.lifecycle' not found in catalog` until
   `touch packages/host-runtime/rust/src/catalog.rs` and a rebuild. The source and the crate's own tests were right
   throughout.
2. Closing gate and land:

       fgos release check --worktree <checkout of plan/semantic-search-space>
       fgos land plan/semantic-search-space

   The land's regenerate chain rewrites `mutation-census.v1.json`, the command contracts, the skill copies and the
   authority views; they were regenerated here on the merged tree and should come out unchanged.
3. Not run here, for the land machine or the release: `cargo deny check` with the network;
   `test/rust-host/release-tree.test.mjs` against a release build; the 82 heavy Node files the affected run defers
   to the full suite; `fgos submit` / `fgos knowledge handoff` admission of the new spec through the documentation
   write door.
4. After the land and before the new release is activated, the old `fgos` in this repository reads a rule profile
   that no longer carries `audit:`: the rule check with search fails with "audit.implicit.min is not declared" and
   `fgos backlog add` reports `dup-check-skipped`. It clears on activation. Other projects are not affected.
5. Plan and phase statuses, the backlog rows for the named debt and the board line are facts of the work-item door
   and were not written here.
6. Each index rebuilds once at its new path (`doc-locate`: about 5 minutes on this corpus). The old directories
   named in the changelog fragment may be deleted by their owner.

## Worktrees and scratch

- Integration worktree: `/home/vantt/projects/forgent-worktrees/261210-1810-semantic-search-space` (clean, pushed).
- Removed during the run, all created by this run and never holding unpushed work: three unused wave-2 worktrees, a
  detached recall worktree at `519bdd47ac`, a detached probe worktree of main.
- Scratch left in place (nobody deletes it by hand): under the integration worktree `.fgos/runtime/tmp/`
  (`authority-recall/`, `rows-threshold/`, `authority-space/`, `phase-03/`); `/tmp/fgos-work/recall-pin-v090/`;
  `/var/tmp/fgos-ss-tmp/`; the session scratch directory of this run.
