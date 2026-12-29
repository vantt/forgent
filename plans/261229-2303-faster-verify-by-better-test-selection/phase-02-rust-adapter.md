# Phase 2: Rust adapter with complete inputs

Capability: `code:implement`. Implements D16, D20 and rows p-cgys5qk6a2, p-wml7z4k6zz. Criteria 2, 14, 17 and the Rust half
of 1.

## Inputs

- `test/adapter.rs` and `test/adapters/rust/` from phase 1. Audit rows A1, A4, A11 of the discussion.

## Files

`domains/coding/rust/src/test/adapters/rust/**`, `domains/coding/rust/tests/rust_adapter.rs`, the doctor registry,
`packaging.rs`, and this phase's report file.

## Steps

1. **Measure first.** Run the test binaries of six crates (two large, two that start processes, two small) three times
   plain and three times under `strace -f --seccomp-bpf -e trace=%file,getdents64`, set through
   `CARGO_TARGET_<triple>_RUNNER`. Write `reports/measure-tracing.md`: wall time, CPU, new reds. Over 20% more wall time, or
   any new red: skip step 3 and mark runtime reads unknown.
2. Compile inputs: after compiling, read the `.d` files of each test binary and of the workspace crates it links, resolve
   them to repository paths, drop compiled output.
3. Runtime inputs: the runner wrapper logs per binary; fold opens, stats and probes (also of paths that do not exist, F3)
   and directory listings. A listing records the directory's names, not the content below it. A binary whose log is
   missing, cut or empty has unknown runtime reads.
4. Unit of choice: the test binary (crate and target). A path inside a crate reaches that crate and its dependents by the
   crate graph; a path in an input list reaches the binaries that list it, wherever it lies; a path in neither reaches
   nothing and is named as such. A binary with unknown runtime reads is always reached unless `inputs` declares them.
5. `Cargo.lock`: compare the package sets (name, version, source, checksum) of both sides. Equal sets: reach the workspace
   crates whose own edges changed or that reach a package whose edges changed. Different sets: reach everything. The root
   `Cargo.toml` and the toolchain files still reach everything.
6. nextest (A11): find the report through the target directory Cargo itself reports (`cargo metadata`), and run doctests
   only for the chosen crates that have a library.
7. Plain `cargo test`: the adapter turns its output into the same JUnit; counts that do not add up are a failure without a
   name.
8. Add a doctor row that warns when `strace` is missing.

## Verification

`cargo test -p fgos-coding --test all rust_adapter_` and `runtime_reads_`, then `fgos coding test run --base <plan branch>`.
Pass: green. A real two-crate fixture workspace covers each case of criterion 2 and each sample file of criterion 1.

## Rollback

Revert the phase merge.
