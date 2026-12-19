# Closing report: macOS lock driver

Delivered by applying the existing macOS lock-driver commits on top of main (after the node-suite plan landed),
moving the fsync door counts, and removing `fgos-git` and `fgos-holder-lock` from the macOS leg's exclusions.

## Criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | run 50521507595 `lock-driver (macos-latest)` step `Lock flag measurement`: success; the rule is in `docs/platform/process/spec.md` (measured in run 50479201721) |
| 2 | met | same job, `Process tests`: success; `Holder-lock tests`: success |
| 3 | met | same job, `Holder-lock tests`: success (no `borrow-unsupported`) |
| 4 | met | same job, `Workflow lock tests` (`case_state`): success |
| 5 | met | same job, `fgos-git tests`: success (step fails if either refusal text is in the log) |
| 6 | met | `exchange_paths` in `fgos-durable-file`; `rg renameat2 packages` finds the call only there; the two other hits are syscall-number lists in `fgos-git` tests (`recovery_matrix.rs`, `land_crash_matrix.rs`), not copies of the call |
| 7 | met | Linux: `cargo test -p fgos-process -p fgos-holder-lock -p fgos-durable-file`, `-p fgos-git` (139 tests), `-p fgos-workflow --test case_state` green; `cargo fmt --all --check` clean; `cargo check --locked --all-targets` for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` (process, holder-lock, durable-file, git) clean; `fgos coding authority check --all` ok |
| 8 | met (proven) | `ci.yml` macOS leg now runs both crates; `ci.yml` dispatch run 50523172093 `cross-os (macos-latest)` ran both with no failure from them |

## Changes beyond the commits taken from the earlier branch

- The fsync door allowed counts (`packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml`)
  moved with the exchange: durable-file 4 to 5, git native lock 2 to 1, tombstone 5 to 4. The Node architecture test
  `every door row holds` failed on Linux shard 2 without it (run 50523172093); it passes after.
- Mutation census regenerated (scan twice, stable).

## Status of the legs

Run 50523172093 (`ci.yml`, dispatched on the plan branch, before the door-count fix):

- Linux: `cargo (workspace)` success; `test shard (2/5)` and `test (ubuntu-latest)` failed only on `every door row holds`, fixed here (rerun, run 50527781138: all five `test shard` jobs and `test (ubuntu-latest)` success).
- macOS `cross-os`: `cargo test` red on one test only: `fgos-process` `containment_conformance::macos_tree::tree_ends`
  (`escapee survives only on drivers that name that escape`). Trunk flake, not this plan: it failed on main run
  50504853514 and passed on main runs 50520458332 and 50514786296; process containment on macOS is a non-goal here.
  Owner row: macOS tree containment (process-containment). The npm step was skipped because cargo test is red.
- Windows `cross-os`: `npm test` red with `lock-driver-unavailable` (the full-suite queue needs the lock helper on Windows); unchanged by this plan, the known Windows leg red (rows p-255ethjzzt, p-uaodratg6d).
- `holder-lock-cross-platform` run 50521507595: `crates (macos-latest)` and `crates (windows-latest)` red on `fgos` app tests (doctor workflow/identity/supervision, 133 on macOS), none in holder-lock or git; not this plan.

Still left out of the macOS leg: `fgos`, `fgos-questions`, `fgos-work-state`, `fgos-checkout`, `fgos-mailbox`,
`fgos-execution-engine`, `fgos-run-supervisor`, `fgos-distribution`, `fgos-observe`, `fgos-workflow`, `fgos-coding`.
