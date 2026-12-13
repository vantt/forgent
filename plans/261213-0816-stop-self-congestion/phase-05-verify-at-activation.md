# Phase 5: verify the release once at activation

Parked: reviewed and committed on its branch (see reports/lead-261214-0039-wave-1-review-dispositions.md), but the land door refuses git-output-limit at prepare; lifts: supervisor

This phase waits on owner question 3 (`reports/question-3.json`, q-id pending). It reverses the 2026-11-12 owner decision
"The host verifies a release without a cache" (`docs/platform/host-invocation-routing/spec.md:234`), so it is a
trust-boundary change. If the answer is "keep verifying every call", the phase is set `withdrawn`, and the lead
records criterion 6 as named debt.

## Inputs

- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md` F3: every host call that needs the
  payload re-hashes the 117 MB, 931-file release, including the 20 MB addon. Doctor starts 101 `internal seat-binding`
  host processes, and each one pays again.
- `docs/platform/host-invocation-routing/spec.md:234`: the 2026-11-12 decision (the host stopped hashing itself, and no
  fingerprint cache was added because "a cache would add a trust surface"). It is reopened if a re-measure still shows
  host overhead above 30 ms. The audit measured 154 ms extra (190 against 36 ms) under load.
- Code:
  - `apps/fgos/src/legacy_exec.rs:72-181` (`resolve_payload`, `verify_payload`, `verify_release_files_except_running`);
  - `packages/distribution/rust/src/verify.rs` (the file verifier);
  - `packages/distribution/rust/src/lib.rs` (activation: find where `activation.json` gets `status: ready`).
- Prior art: `dc29c054f5` ("stop hashing the running host binary and read the addon once per legacy call") and
  `ef40d6179c` ("the bridge verifies the payload once").

## Footprint

`apps/fgos/src/legacy_exec.rs`, `apps/fgos/tests/cli_tests.rs`, `packages/distribution/rust/src/verify.rs`,
`packages/distribution/rust/src/lib.rs`, `packages/distribution/rust/tests/native_addon.rs`,
`docs/platform/host-invocation-routing/spec.md`, `docs/platform/packaging-distribution/spec.md`.

## Steps

1. **Measure first.** On the activated release, with no sync child alive and no heavy job running, take the median of
   15 runs of `fgos backlog query ready` before and after `FGOS_ACTIVE_RELEASE_PATH`-pinned verification. Record the
   numbers in `plans/261213-0816-stop-self-congestion/reports/verify-measure.md`. The lead copies them in at
   integration; this phase does not write the plan directory.
2. **The stamp at activation.** Activation already hashes every file. After it verifies a release, it writes a stamp
   beside the activation record: for each declared file, its path, size, inode, `mtime_ns` and `ctime_ns`, plus the
   manifest digest. A user cannot set ctime back without root, so a changed byte always changes it. Write the stamp
   through the existing durable-file door (`fgos_durable_file::replace_durably`).
3. **A stat-only check per call.** `verify_payload` reads the stamp. If the manifest digest matches and every declared
   file's stat matches, it accepts with no file read. On any mismatch, or a missing or unreadable stamp, it runs the
   full verification as today. A refusal is unchanged. The running-host exception of `dc29c054f5` stays.
4. **One verifier.** The stamp writer and the stat check live in `packages/distribution/rust/src/verify.rs`, next to
   the full verifier. `legacy_exec.rs` calls them, and keeps no copy of either.
5. **Tests**, in the files that own the verifier's proofs:
   - `apps/fgos/tests/cli_tests.rs`: "an intact activated release serves a payload verb by stat check", and "a
     declared file whose bytes changed is refused even with a stamp present".
   - `packages/distribution/rust/tests/native_addon.rs`: "a changed addon is refused through the stamp path".
6. **Specs.**
   - In `docs/platform/host-invocation-routing/spec.md`, add a 2026-12-13 decision entry that supersedes the
     2026-11-12 one by its date and title. Name the owner's question id, the measurement and the reverse path.
   - In `docs/platform/packaging-distribution/spec.md`, add one sentence on the stamp in the activation section.

## Verify

```bash
cargo test -p fgos --test cli_tests
cargo test -p fgos-distribution --test native_addon
cargo test -p fgos-distribution --lib verify
```

Pass: green. The measurement report shows the per-call cost after the change.

## Rollback

`git revert` the phase commit. An older host ignores the stamp file and verifies every file, as today. The stamp is
removed with its release.
