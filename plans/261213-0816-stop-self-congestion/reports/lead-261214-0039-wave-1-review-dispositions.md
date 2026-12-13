# Wave 1 (phases 4 to 7): results, review dispositions, land state

Lead head `forgent-261213-0816-stop-s-ba776`, 2026-12-13/14. Every phase ran as a unit on its own worktree
(`forgent-worktrees/261213-0816-stop-self-congestion-p0N`, branch `stop-self-congestion/p0N`). Each branch was
reviewed by an independent reviewer with the phase file as spec, and each accepted finding was fixed by another unit
and then rechecked.

## Branch state

| phase | branch tip | commits | land |
|---|---|---|---|
| 4 | 62a54f133a | d94d65d5e2, 62a54f133a | refused `git-output-limit` at prepare (c-26726-1797180458997) |
| 5 | 1183420579 | 6e67208315, 840e913c73, 1183420579 | not tried (same door) |
| 6 | 622a68a34e | 622a68a34e | refused at fast-forward (c-60581-1797182509050, raced `plan/ssc-p09`), then at prepare (c-61423-1797182561432) |
| 7 | 3577e21fa0 | c7f8320c6a, 3577e21fa0 | not tried (same door) |

Phases 4 to 7 are parked through the work-item door. The supervisor lifts them by clearing the land prepare refusal
(events 7ef573865bf282da, 03e23ecb6af849e5). The same refusal parked `domain-agnostic-item-component` phase 14.

## Dispositions

**Phase 4.** Accepted and rechecked: a test comment cited a proof in `legacy_exec.rs` that does not exist (it now
cites `cli_tests.rs`), and the query test's comment was misleading. Rejected: "the second test repeats an existing
proof", because the brief asks for that case. Rejected: "the commit needs a body", because there was no early refusal to
name. Deferred: a guard that `Scene::with_store` runs only in a child process.

**Phase 5.** Accepted and rechecked:
- (blocking) activation (`init.rs` `preflight_candidate`) is now the only stamp writer, and the host only reads the
  stamp. The footprint was widened with `init.rs` for criterion 6 (supervisor widen, ticket c-57794-1797181918367).
- the manifest digest travels inside the `FilesVerified` proof;
- the changed-bytes tests change size, so a coarse timestamp cannot hide the change;
- the `..` comment is corrected;
- the specs say "unchanged since the last full verification", and the stamp sentence is in the Activation Boundary
  section;
- a proof that leaves the running executable unhashed names no digest, so it can never be stamped (1183420579).

Accepted deviation: the stamp lives in the release directory of the machine store, not beside the activation record.
**Carry to phase 8 and criterion 9:** the first release that carries this change is activated by the old `fgctl`,
which writes no stamp. The per-call saving, and phase 5 step 1's after-measurement, show only after a later
activation by the new `fgctl`. Step 1's measurement could not be taken in a sandbox.

**Phase 6.** Accepted and rechecked: the `test-affected.mjs` change is narrowed to a wrapper (the old body is not
re-indented, so the sibling `narrow-test-evidence` rebase stays clean), and test cases were added for rust-only heavy
and light runs. Deferred: a nested heavy run stages the lock driver twice, as the full run already does. **Carry to
phase 8:** criterion 7 says "more crates than the threshold", while the phase and the code use "6 or more"; align
plan.md's criterion 7 wording.

**Phase 7.** Accepted and rechecked:
- (blocking) the marker-freshness test failed to prove the change; it now uses a 30 s marker with `waitSec: 1`;
- (blocking) the ticket now names the holder, and the 10 s marker refresh is proved;
- the marker refresh is atomic, with no delete first;
- the `_MS` suffixes are removed from the `Duration` constants;
- the `gate_settings` doc covers an invalid `waitSec`;
- the spec states that an unbounded release run holds `.fgos/runtime/release/lock`, so a rollback is refused
  meanwhile, and that `release.gate.waitSec` restores the bound.

Known limit: the unset-wait test cannot tell the new code from the old 1800 s bound without a 30-minute wait.
**Carry to phase 8:** add the release-lock hold to plan.md's risks.

## Tests run by the lead

- Phase 6 verify in the worktree: 85 pass, 4 fail. The 4 failures (fixture root, and the SIGTERM/SIGINT/SIGHUP gate
  kill tests) fail the same way on trunk in this confined session, because `/var/tmp` is read-only. The 3 new tests
  pass.
- The lead could not run the Rust verify: `ort_sys` does not link in the lead's confined target dir (friction
  recorded). The Rust proofs rest on the units' passing rounds and on the land door's `cargo test {crates}` gate.
