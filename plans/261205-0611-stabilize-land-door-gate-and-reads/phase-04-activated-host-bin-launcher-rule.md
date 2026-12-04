# Phase 4: The activated host binary is resolved by the launcher's rule

Capability: `code:implement`. Row: `p-ah335xpqcj`.

## Facts

The launcher runs `<absolute state root>/releases/<artifactDigest>/bin/fgos` and refuses a digest that is not `sha256:`
plus 64 lowercase hex or a state root that is not absolute (`packages/distribution/rust/src/launcher.sh:118-132`).
`activated_host_bin` (`packages/host-runtime/rust/src/activation.rs:31-51`) reads `releasePath` and only checks it lies
inside the release store, so if `releasePath` and `artifactDigest` disagree, the managed timer
(`packages/distribution/rust/src/timer.rs`, which names only `activated_host_bin`) and plain `fgos` run different
releases. Other callers: `apps/fgos/src/wiring/doctor/identity.rs`, `packages/distribution/rust/src/lib.rs`,
`packages/run-supervisor/rust/src/attempt_step.rs`, `packages/run-supervisor/rust/src/head_request.rs`.

## Steps

1. `activated_host_bin` resolves `releases/<artifactDigest>` (and the `sha256-<hex>` fallback the launcher reads) under
   the absolute release root, refusing a bad digest; a `releasePath` that names a different release is refused, not
   followed. The launcher is not changed; the rule is the launcher's, stated once in the function's doc comment with the
   launcher lines it mirrors.
2. Tests in `packages/host-runtime/rust/tests/activation.rs`: a `releasePath`/`artifactDigest` disagreement is refused;
   a bad digest is refused; the normal activation resolves as before. Callers keep their signatures.
3. The timer's comment in `timer.rs` says what the function now guarantees.

## Verify

`cargo test -p fgos-host-runtime --test activation` and `cargo test -p fgos-distribution` pass.
