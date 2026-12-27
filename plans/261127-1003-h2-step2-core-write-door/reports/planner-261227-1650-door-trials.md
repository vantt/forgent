# Trials before the phases: read-only index, ticket place, search at commit

Run by the planner on 2026-12-27, on fg-server, at `61feac3953`, inside a confined planner head (the project tree is
read-only there except `plans/`). They answer the three points of discussion ds-lorujvg22u section 6, "Phải thử trước".
The probe was a small Rust program on `pkm-core` v0.9.0 (the pinned tag); it is not kept.

## 1. The main index opens without write access: yes, from a head; not run from a worker

| Corpus | Profile | Graph index | Result |
|---|---|---|---|
| main `docs/` | the stored one | main's, read-only | state `ready`, 43,043 of 43,043 chunks, vectors on, candidates returned |
| main `docs/` | a copy | a private temporary one | the same |
| a linked worktree's `docs/` | a copy | a private temporary one | the same |
| a linked worktree's `docs/` | the stored one | main's, read-only | the same |

The model loaded from the machine model folder. pkm opens the database with `mode=ro` and falls back to `immutable=1`
when it cannot create the side files, and has its own test for a read-only directory
(`crates/pkm-search/tests/worker_lifecycle.rs`, `reader_still_answers_when_the_db_dir_is_read_only`). What fails today is
fgOS's `prepare` (`packages/semantic-search/rust/src/prepare.rs`), which rewrites `profile.yaml`.

**A worker was not started**: `fgos can-i run` answers `ask` for a planner. By the code, the worker's cage starts from the same
read-only bind of the whole host (`packages/execution/engine/src/confinement/driver/bwrap.rs`), and the hidden roots
(`confinement/policy/roots.rs`) do not include `.fgos/runtime/search-spaces` or the model folder. Phase 9 proves it with a
real worker.

**A danger found.** `prepare` deletes and rebuilds an index that was recorded for another corpus directory
(`recorded_for_another_root`, `start_over`). An unconfined call from a worktree that pointed main's index at the worktree's
`docs/` would delete main's index. So the corpus of the index stays main's `docs/`, always.

## 2. Where a ticket lives: `.fgos-doc/` at the root of the checkout

By reading the grants (not run): a worker's `workspace` grant makes its whole checkout writable; a head's `linked-worktree` grant
makes it writable except `.git` and `.fgos` (`confinement/policy/resolver.rs`). So `.fgos/` is out, `/tmp` is private to each
launch, and a directory at the checkout root is the one place both can write and the committing host can read. It holds its own
`.gitignore` with `*`, so no project has to change its ignore file, and the settlement and the clean-tree check do not see it.
One door removes a work item's checkout with `IgnoredBytes::Preserve` (`packages/execution/checkout/src/work_remove.rs`), which
refuses ignored bytes: phase 13 tests that case.

The discussion says a worker cannot repair a refused commit. It can: the runner returns a hook refusal to the producer for one
more round, at most 20 lines and 2,000 characters (`hook_feedback_brief` in `packages/execution/engine/src/unit_run/run.rs`).

## 3. `search-again` and `near-copy`: cheap with a short query, up to 30 % false returns

Sample: 60 changes drawn at random (seed 7) from the 324 changes, in 172 commits, that made one place in a maintained
document at least 40 words longer after 2026-12-19 02:00. The index was last written before that, so it does not hold the
searched text.

| Query | Time per search | Edited document in the top 10 | top 3 |
|---|---|---|---|
| the added text, up to 6,000 characters | median 26 s, only 6 finished in 110 s | 5 of 6 | 5 of 6 |
| its first 60 words | 5 s and 42 s, only 2 finished in 55 s | 2 of 2 | 1 of 2 |
| its 12 most distinctive words | median 0.15 s, 95 % under 0.88 s, worst 0.95 s | **42 of 60** | 35 of 60 |

"Distinctive" is: in at least 2 and at most 10 % of the corpus documents, the 12 rarest, in the order of the text. Four probes at
once on the same machine took 59 s for a question that takes 0.3 s alone, so every check needs a time limit.

If every edit was in the right place, `search-again` would return 18 of 60 (30 %) by mistake. Nobody judged the 60 edits, so 30 %
is the most it can be on this sample, not the measured error. That supports starting at record-only (WD-D6).

`near-copy`, by the share of 8-word runs of the added text found in one other document: 2 of 60 reach 0.5, both against the
generated `docs/platform/README.md`. The next highest is 0.17. Without generated files there was no hit. The scan of 1,010
documents for all 60 took 0.8 s.

## 4. Found beside the question

A paragraph-sized draft makes `fgos doc locate` itself slow: 7 s for 40 words, 36 s for 52 plain words, over 50 s for a plain
English paragraph of 58 words. That is every write through the door. Changing it changes the ranking, which is outside this plan:
backlog row `p-6jn2eledaj`.
