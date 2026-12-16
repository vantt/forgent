# Audit: branch edits dropped by merges since 2026-12-08

**Result: no land on main dropped a branch's Rust edit.** Two merges made on a branch did drop lines from the other side;
both fixes have a replacement on main, so nothing found so far needs restoring.

Range: 2026-12-08 00:00 (+07:00), the day the Rust globs entered `land.regenerate.files`, to `d9cf4aa606` (2026-12-16).

| Measure | Count |
|---|---|
| Two-parent merges reachable from main, replayed | 274 |
| Of those, merges made on main | 149 |
| Conflicted Rust or partly generated files | 26, all in merges made on a branch |
| Merge results that kept one side and lost lines of the other | 4 files in 2 merges |

## The two merges that lost lines

| Merge | Files | Lost change | Replacement on main |
|---|---|---|---|
| `6d77af7b85`, 2026-12-14, `fix/speed-all` into `land/speed-all` | `machine_private.rs`, `peer.rs` in `packages/execution/engine/src/confinement/cleanup/probes/` | `1a9de7e5c9`: the doctor's probes keep their private `/tmp` in their own scratch directory | `2f4c389e75`: the same files pass `tempRoot` under the probe's own directory |
| `93a6b6df66`, 2026-12-15, `origin/main` into `plan/semantic-search-space` | `src/store.rs`, `tests/store.rs` in `packages/agent-context-engine/rust/` | `1de1c74f33`: rebuild a row search view recorded for another vault | `8202520b19`: the index starts over when `owner.json` names another root (`packages/semantic-search/rust/src/prepare.rs`), with a test in `tests/thread_spaces.rs` |

The replacements were confirmed by reading the code and commit messages. Their tests were not run here; phase 2 runs
`cargo test -p <crate>` for `packages/semantic-search/rust` and for the confinement probes.

## Method

`audit-dropped-edits.py` replays each merge with `git merge-tree` and lists the conflicted files. It compares the
recorded result with both parents, Rust after `rustfmt`, and counts lines a parent added that the result lacks.

Besides Rust it covers the eight files in the list of which only a block is generated, because the land can drop
hand-written text in them the same way.

## Limits

- It covers merges reachable from main. Branches that never landed are outside it.
- It sees conflicts only. An edit lost in an ordinary commit is not a merge fault and is not looked for.
- One merge with three parents (`9852ec4c7d`, two fix branches joined on a branch) was skipped.
- In 20 conflicted files the result matches neither side, so someone merged by hand. In 10 of them at least one added
  line is missing from the result, which a correct merge can also cause. The largest is 17 lines of
  `packages/run-supervisor/rust/src/head_request.rs` in `3d85ad74d2`. These 10 were not reviewed line by line; phase 2
  reviews them.
- Lands keep using the old door until a release carries the fix, so the audit has to be run again for that period.
