# Phase 4 closing note: gate-only cargo compile environment (p-rqwepjefce)

Criterion 6: met. Decided on the full workspace by the protocol (`measure-protocol.md` section 6 has every repeat):
the gate's cargo child now gets `CARGO_PROFILE_DEV_DEBUG=line-tables-only` (arm D) through the spawn port's `env`.
`CARGO_INCREMENTAL=0` (B), B plus line tables (C) and `split-debuginfo=unpacked` (E, asked for after phase 5) are
dropped with their numbers recorded.

| `ws` arm, median of 3 | wall s | CPU-s | written GB | test executables |
|---|---|---|---|---|
| A, today | 469.2 | 262.5 | 16.0 | 15.1 GB |
| B, `CARGO_INCREMENTAL=0` | 527.3 | 428.1 | 16.9 | |
| C, B + line tables (2 reps) | 190 | 321 | 6.3 | 7.9 GB |
| **D, line tables, adopted** | **196.9** | **167.0 (-36 %)** | **7.1 (-56 %)** | **7.7 GB** |
| E, split debuginfo | 224.1 | 163.7 | 7.0 | 6.7 GB + `.dwo` |

Why D over E (equal on CPU-s and bytes): D's first build in a shared target dir recompiles only workspace crates,
E's every unit including third-party ones (688 CPU-s); D is one value on every OS, E is refused by stable rustc on
Windows MSVC. Both keep file and line in a panic backtrace (checked on a scratch crate).

Cache split: the env changes cargo's metadata hash, so gate and dev artifacts live side by side in a shared target
dir. The first gate there compiles the workspace crates once more (about 500 CPU-s, about 12 GB more in the dir);
after that switching rebuilds nothing (measured: 1 package, 2-3 s, each way). The land, release and per-head targets
see only gate builds. No `Cargo.toml` change and no owner question are needed.

## What changed

- `domains/coding/rust/src/test/run.rs`: `CARGO_GATE_ENV` on the cargo `ChildSpec`.
- `domains/coding/rust/tests/test_run.rs`: the owning heavy-run test asserts the cargo child carries it and the Node
  runner does not (fails with the env removed: `left: None, right: Some("line-tables-only")`). No new test.
- Outside the phase footprint: `docs/how-to/use-fast-test-feedback-commands.md` (two sentences: the user doc of the
  run), `changelog.d/261219-1345-gate-cargo-line-tables-only.md`, `packages/git/contracts/mutation-census.v1.json`
  (regenerated: `run.rs` and `test_run.rs` digests).

## Follow-up ideas (owner's choice, not done; RUL104)

- Developers' own builds on line tables too (`[profile.dev] debug = "line-tables-only"` in the root `Cargo.toml`):
  every dev build would get the same -36 % CPU-s / -56 % bytes and no target dir would hold two sets. Cost: no local
  variable or type info in a debugger. Evidence: section 6, arm D; the dependency half of this was already decided the
  same way (`[profile.dev.package."*"]`).
- Criterion 10's live proof now also covers this env: after the next activated release, the protocol re-run on
  `fgos coding test run` should show test executables about half the size.

## Gates (worktree `ge13`, rebased on origin/main daa6563f81)

| gate | exit | note |
|---|---|---|
| `cargo fmt --all --check` | 0 | |
| `cargo clippy -p fgos-coding --all-targets -- -D warnings` | 0 | |
| `cargo test -p fgos-coding --no-fail-fast` | 0 | 100 + 153; the owning test fails with the env removed |
| one-door scan (`--write-census`); census tests (3 files, 15 tests) | 0; 0 | census regenerated after rebase |
| `fgos coding plan check plans/261218-2353-rust-test-run-faster` | 0 | |
| `fgos coding test run --base daa6563f81` | 1 (cargo 101) | node 862/862 green; cargo red only from `ld` SIGBUS: the disk filled (1 GB free) because the measurement dir held 84 GB. Environment, caused by this phase's measuring; dir deleted |
| same, `--only rust`, fresh target dir | stopped | 49 test binaries green, none red, when stopped inside `wal::ten_thousand_terminal_operations...` (over 20 min at load 2) because the owner asked to land now |

The activated `fgos` runs trunk's `run.rs`, so these runs did not use the new env; the env is proven by the owning
unit test and by section 6's measurements. Friction recorded: `disk-full-during-cargo-link`.
