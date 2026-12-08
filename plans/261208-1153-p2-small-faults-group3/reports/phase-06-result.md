# Phase 6 result: identity group

Cause (baseline): `identity-shared-directory` ran `ssh-keygen` 1 925 times: 963 `-l` (fingerprint, one per verified
signature), 962 `-Y verify`, 24 `-y`.

Prior art: `git log -S'ssh-keygen'` shows the verify path came with the I5 signing work and was never cached; the shared
fold already keeps a verified-payload cache, but a doctor read without that cache still calls `signing::verify` per event.
Callers of `signing::fingerprint` / `verify` (rg): shared.rs, mailbox_ingest.rs, mailbox_remote.rs, doctor identity rows;
none change signature.

Fix (`packages/identity/rust/src/signing.rs`): `fingerprint` keeps a process-wide map public key -> `SHA256:...`
(a pure function of the key text; only successes kept). The `-l` run happens once per distinct key per process.
`verify` is unchanged otherwise: every signature still gets its own `-Y verify` against a one-key allowed-signers file,
and the pin check still runs.

Test (`packages/identity/rust/tests/signing.rs`, unix): a PATH wrapper logs each `-l` request (still runs the real
program); minting a key, signing 5 and verifying 5 asks for one fingerprint of the key (6 without the fix, checked by
disabling the lookup); a signature by another key under the first key's claim still fails `bad-signature`.
No existing test counted spawns.

Spec: one sentence added to the Library door bullet of `docs/platform/identity/spec.md`. Changelog fragment:
`changelog.d/261208-1153-p2-small-faults-identity-doctor.md`.

Tests: `cargo test -p fgos-identity` all green (5 repeated runs of signing.rs stable); `cargo test -p fgos doctor` 199 passed + 7 passed, 0 failed.

## Numbers
- Spawn count (computed, not re-straced): `-l` 963 -> about 2 (distinct keys), total 1 925 -> about 964 (962 `-Y verify` + 24 `-y`; the `-y` runs read the own key file and remain).
- Before (baseline report, optimised build, warm): row 10.8-18.7 s.
- After: 25.2 s on an UNOPTIMISED dev build at load 20 falling to 10 (full doctor 3m34 s). Not comparable with the baseline
  and I did not build an old-code dev binary to compare, so there is no measured before/after on equal terms.
  Expected gain from standalone costs: 961 x 2.6 ms = about 2.5 s idle, more under load (spawn cost scales with load).
- Phase 9 should re-measure on the optimised build at idle load.

## Not done / limits
- The 962 `-Y verify` spawns remain: they are the signature checks; removing them would skip verification, or need a
  crypto crate (spec: no crypto crate). The remaining larger lever is the verified-payload cache (`shared::write_cache`)
  being written by a read; doctor reads deliberately never write it. Owner decision if more than this is wanted.
- The 24 `-y` runs (own key read per own-machine signature) left alone: file-dependent, not a pure value.
