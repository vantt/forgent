# Phase 1: Unknown push outcome settles by reading the remote

Honors D1 (§6.1): after `RemoteOutcomeUnknown` or a publish failure after a push, read the remote target ref once
(a read, never a re-push); holds the candidate -> delivered; does not -> roll back; unreachable -> today's
`unsettled()`. Criterion 1. Capability: `code:implement`.

## Inputs

- `plans/discussions/ds-ikrebviq4h-landing-load-dirty-main/DISCUSSION.md` §3 F1-F5, F8; §6.1.
- `packages/supervision/rust/src/land.rs`: branch land order `:1403-1544` (push `:1500-1510`, publish `:1520-1527`),
  `unsettled()` `:1383-1399`, `abandon()` `:1250`, `release_delivered()` `:1237`, clean-rejection path
  `:1365-1377`; paths land `:2753-2814` (unknown kept at `:2792`), `undo_commit()` `:2829`, refusal
  `land-remote-outcome-unknown` `:2161`, `:2894`.
- `packages/git/rust/src/publication.rs`: `RemoteOutcomeUnknown` sources `:207`, `:223`, `:1083`, `:1793`; the
  existing `ls-remote` calls `:1518`, `:1716`; `remote_call` `:1398`.
- `docs/platform/git/spec.md` "no blind re-effect" (read only; phase 4 owns that file in this wave).
- Tests: `packages/supervision/rust/tests/land.rs`, `packages/git/rust/tests/land_crash_matrix.rs`.

## Files it may write

- `packages/supervision/rust/src/land.rs`
- `packages/supervision/rust/tests/land.rs`
- `packages/git/rust/src/publication.rs`
- `packages/git/rust/tests/land_crash_matrix.rs`
- `apps/fgos/src/wiring/supervision.rs` (only if the land port needs the remote read passed in)
- `docs/platform/supervision/spec.md`
- `changelog.d/261129-0800-land-unknown-push-settles.md`

## Steps

1. Impact first: `fgos dispatch decide --for impact-analysis --json`; with GitNexus full, run `impact` upstream on
   `unsettled`, `undo_commit` and the branch/paths land functions; cross-check with
   `rg -n 'unsettled\(|undo_commit\(' packages/supervision`.
2. Find the one remote read to reuse: the `ls-remote` call in `publication.rs` (`:1518` / `:1716`). Expose it on
   `GitDriver` as a read of one remote ref's object id if it is not already public; no new transport, same grants,
   same timeout bound. Name in the commit which function was reused.
3. In the branch land, where the push answers `RemoteOutcomeUnknown` and where publish fails after a push: read the
   remote target ref once. Object id equals the candidate, or the candidate is its ancestor -> continue as delivered
   (publish locally, `release_delivered`). Ref readable and the candidate is not in it -> `abandon` (as the clean
   rejection, F2) and refuse with the push's own code, retryable. Read fails -> today's `unsettled()` refusal,
   unchanged. Never push again.
4. Same in the paths land (`:2792`): delivered -> keep the commit, settle as delivered; not delivered ->
   `undo_commit` (as F5); read fails -> keep today's behaviour.
5. Tests, one owning proof per behaviour (principle 8):
   - `packages/git/rust/tests/land_crash_matrix.rs` (or `publication.rs` tests if the read is new there): the remote
     read answers the ref's object id, and an error for an unreachable remote.
   - `packages/supervision/rust/tests/land.rs`: one test per outcome with a push transport that answers unknown
     after updating the remote (branch and paths: delivered, no pending Land, candidate freed), without updating it
     (branch: abandoned and settled; paths: commit undone, local main back), and with the remote unreachable
     (`land-remote-outcome-unknown`, `fgos git recover` named). Extend the existing unknown-outcome test rather than
     adding beside it; name the test that owns each case.
6. `docs/platform/supervision/spec.md`: where the land door says an unknown outcome needs `fgos git recover`, say it
   reads the remote first and only an unreachable remote stays for `recover`; add a decision-history row citing
   `ds-ikrebviq4h` D1. Grow the existing section (`fgos doc locate` first).
7. `changelog.d/261129-0800-land-unknown-push-settles.md`: `- Fixed: a land whose push outcome is unknown now reads
   the remote once and settles itself as delivered or rolled back; only an unreachable remote still needs
   \`fgos git recover\`.`
8. Commit message describes the behaviour (no plan ids).

## Verify

`cargo test -p fgos-supervision --test land` and `cargo test -p fgos-git --test land_crash_matrix` green, then
`cargo test -p fgos` (wiring). Pass: the new delivered and rolled-back cases fail on the base tree (they end in
`land-remote-outcome-unknown`) and pass after.

## Rollback

`git revert` the phase commit; the door returns to refusing every unknown outcome for `recover`.
