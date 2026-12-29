# Phase 4: Rust adapter with complete inputs

Capability: `code:implement`. Implements D16, D20 and rows p-cgys5qk6a2, p-wml7z4k6zz. Criteria 2, 14, 17 and the Rust part of 1 and 4.

## Inputs

- The contract of phase 2, the numbers and wrapper of phase 3, audit rows A1, A4, A11.

## Files

As in the phase table.

## Steps

1. Keep today's reach: a path in a crate, or beside it in its package, changes that crate and all that link it. A path under
   a directory with no crate is left to the lists instead of reaching everything.
2. Compile inputs, per crate and target, binaries included: take the compiled files from Cargo's JSON messages, read their
   `.d` files, and the `rerun-if-changed` lines of build scripts. A changed path among them counts as a change of that
   crate.
3. Runtime inputs from the wrapper of phase 3, now part of the pack: opens, stats, probes of paths that do not exist (F3),
   listings. Join the logs of all processes of one binary. Starting a workspace binary records that binary's crate. A lost
   or cut log, or a binary in `untraced`, means unknown. A binary that is red under the trace runs once more untraced:
   that run decides, its runtime reads are unknown, the result is recorded as flaky so it never counts as proof, and the
   store remembers to run that binary untraced from then on. No configuration is needed for this. Test it with a fixture
   that calls `PTRACE_TRACEME`.
4. Without `strace`: scan the test's sources and every workspace crate it links; a sign of starting a program, reading a
   file or opening a socket in any of them means unknown (`packages/choice/rust/tests/record_shape.rs` reads through a
   linked crate). Only a binary with no sign anywhere needs none.
   Declared `inputs` make a binary known.
5. `Cargo.lock`: compare the package sets (name, version, source, checksum). Equal: reach the workspace crates whose edges
   changed, or that reach a package whose edges changed. Not equal: reach everything. Root `Cargo.toml` and toolchain files
   still reach everything.
6. nextest: write the report to a directory the adapter sets for the run, and delete the old one first. Doctests run only for
   chosen crates that have a library.
7. `cargo test`: turn its output into JUnit per binary; counts that do not add up are a failure without a name.
8. A doctor row that warns when `strace` is missing on Linux, with the row count in `doctor/mod.rs`, its line in
   `setup-doctor-registry.md` and the generated table of the install how-to.

## Verification

`cargo test -p fgos-coding --test all rust_adapter`, `cargo test -p fgos-coding --test all runtime_reads_`,
`cargo test -p fgos --bin fgos doctor`, `node --test test/setup/doctor-registry.test.mjs`, then `fgos coding test run --base <plan branch>`. Pass: green with more than zero tests each. A fixture workspace covers
criterion 2 and the Rust cases of criterion 1. Tests that need `strace` say so and pass by the no-`strace` rule elsewhere.

## Rollback

Revert the phase merge, later phases first.
