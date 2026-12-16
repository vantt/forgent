# `rules` first-query time and `fgos` test binary size

Both numbers fill the slots plan `261210-1810-semantic-search-space` left empty (criterion 13, row `p-nsvu76fsx7`).

Machine: one 24-thread i7-13700, 30 GB RAM, CPU embedding, `rustc` 1.99.0, x86_64 Linux, 2026-12-16. Other agents were
working on it; the load average was about 9 to 11.

Commits: `9746bceb2c` is the land of the semantic-search plan ("after"); `45d3f907a6` is its first parent, the trunk
just before that land ("before").

## `rules` first-query time

Command, with the debug `fgos` built from `9746bceb2c`, on a fresh copy of that commit's tree for each cold run (no
`.fgos/runtime` directory, so no index) and the embedding model already on the machine. The corpus is 37 rule units.

`fgos internal context-engine check --protocol 1 [--paths core/instructions/id-minting.md]`

| Case | Cold (index absent) | Same call again (index built) |
|---|---|---|
| One unit, as at write time (`--paths`) | 9.8 s, 7.1 s, 7.1 s | 4.7 s, 4.6 s, 4.7 s |
| All 37 units (no `--paths`) | 34.5 s, 27.8 s, 27.8 s | 27.3 s, 26.4 s, 30.6 s |

Every run exited 0 with `ok: true` and answered neighbours with scores. The times are whole-process wall times. The
file cache of the operating system was not dropped. The index directory of the space is 3.2 MB.

## `fgos` test binary size

`cargo test --locked -p fgos --no-run` at each commit, each in its own empty target directory, default `test` profile,
`ORT_LIB_PATH` set to the repository's verified static ONNX Runtime 1.31.1. Sizes are file sizes in bytes.

| Binary | Before | After | Change |
|---|---|---|---|
| unit test binary (`src/main.rs`) | 516,301,856 | 530,216,296 | +13.9 MB, +2.7% |
| `tests/all.rs` | 322,251,088 | 324,906,312 | +2.7 MB, +0.8% |
| `tests/backlog_add.rs` | 319,966,648 | 327,302,912 | +7.3 MB, +2.3% |
| debug `fgos` itself (not a test) | 545,146,176 | 550,601,592 | +5.5 MB, +1.0% |

No measured binary of the crate shrank by more than 1 KB, and none grew by more than 2.7%. The size of the stripped
release binary was not measured.

A first build with `--offline` failed to link on both commits, because that flag stops `ort-sys` from using its
prebuilt library. Setting `ORT_LIB_PATH`, as the repository's own scripts do, fixed it.

## Review and one reworded sentence

An independent review of the spec change found nothing blocking. Accepted and fixed: section 5 said `rules` takes "about
5 seconds" with no source, section 12 said only the integration phase fills the slots, and the `rules` row did not label
its warm times.

Section 8 no longer spells out `fgos search-space status` in the doctor paragraph; it says "the `status` verb of this
door". The documentation check at commit time asks the activated release for its verb list, and that release predates
the land that added `search-space`, so it refused the literal command. The meaning is unchanged. Recorded as friction
`doc-health-verb-list-from-older-release`.

## Closing

- Criterion 1 [core]: met. The spec change is on main as `49cfbbb7b0`, section 12, with machine and commits.
- Criterion 2 [core]: met. The land gate passed. The tests named with `--test` (`test/scripts/doc-health.test.mjs`,
  `test/scripts/check-decision-citation-drift.test.mjs`) were not run by the land, because the gate that takes named
  tests does not fire on a docs-only branch. They were run by hand on main after the land: 38 pass, 0 fail.
- Debt: none. The phase worktree and branch were removed by the land.
