# Phase 2: A stale shared gate build directory cannot turn a green tree's doc-tests red

Owner answer to q-zcv6rdywvm (2026-12-05 21:08, via the secretary): **A**. Release checks build in one dedicated, persistent target of their own, reused by every check (release checks already run one at a time), never in the shared land target; no lock on the shared target. This replaces Step 2's lock example and the "never a fresh build directory per check" constraint is kept (one directory, not one per check). Cause: `reports/lead-261205-2039-phase-02-e0463-cause.md`.

Capability: `code:implement`. Row: `p-q3vwjxfg6o`. Depends on phase 1 (both may write
`packages/supervision/rust/src/land.rs`).

## Facts

Two tier-8 release checks at `29404c5dcc` (tickets c-22634-1796397172317, c-26359-1796400543184) passed every cargo unit
and integration test and failed only a doc-test of `fgos_agent_start_context` with E0463 (cannot find crate
`fgos_agent_context_engine`); the same tree passes with a fresh `CARGO_TARGET_DIR`, and the logs show cargo waiting on
the build-directory lock. The release check points `CARGO_TARGET_DIR` at the shared land build directory
(`packages/run-supervisor/rust/src/head_request.rs:2182`, :2247); the land gate does the same in `run_logged`
(`packages/supervision/rust/src/land.rs:1424`).

## Steps

1. Find the cause from the two logs and one reproduction on a scratch copy of the build directory (never the live one):
   what in it makes rustdoc miss the crate (a stale rlib of a renamed or re-hashed crate in `deps/`, two rlibs for one
   crate, or a concurrent build removing files mid-run). Record it.
2. Fix at that cause in the gate's own steps (for example: the check builds the doc-test dependencies before running
   them, or removes the stale artifacts the cause names, under the build-directory lock), never by giving each check a
   fresh build directory and never by skipping doc-tests. A fix that needs the `release` recipe in `.fgos/config.yaml`
   (a `protectedConfigPaths` key) is not done here: the lead stops this phase and asks the supervisor for the owner
   question.
3. A test in `packages/run-supervisor/rust/tests/head_request.rs` (or the land door's test if the fix is there) that
   holds the cause's state and shows the check no longer fails on it.

## Verify

The crate tests of every file changed pass; the integration phase's release check shows the doc-tests green on the
shared build directory.
