# Phase 5 report: session write restores on every publish refusal

- `write_and_publish` (`packages/run-supervisor/rust/src/head_request.rs`) now has one restore path: any publish refusal
  puts an existing file back to its pre-write bytes, or removes a file the write created, but only while the file still
  holds what this request wrote (a concurrent edit stays). `REFUSED_BEFORE_COMMIT` and `PUBLISH_BUSY` are replaced by
  a state check (`head_may_hold`): the file is left only when HEAD of the main checkout already holds the written
  bytes at the path (a refusal such as `land-remote-diverged` or `main-checkout-busy` can arrive after the commit sits
  on local main, and restoring would revert it) or Git cannot answer; a non-repository or unborn HEAD holds nothing.
  The `MAY_HAVE_COMMITTED` code list is gone. The reply still names the refusal code in `publish.refusal`.
- Tests (`tests/head_request.rs`): new case, a `resource-recovery-required` refusal on an existing file leaves it
  byte-identical. The old `land-remote-diverged` case asserted the file stays modified, which is the behavior removed,
  so it now asserts the file is put back.
- New case: a `land-remote-diverged` refusal while HEAD already holds the written bytes leaves the file as written.
- Verify: `cargo test -p fgos-run-supervisor --test head_request`: 99 passed, 1 failed.
  The failure, `only_the_head_request_handover_uses_the_active_payload_and_still_verifies_the_envelope`, is a missing
  `internal_harness` binary at tests/head_request.rs:458 (NotFound); it is the same failure on main and is not touched
  by this change.
- Concern: the reply does not add a new "verb to run" field; the refusal code and detail from the publisher already
  carry it.
