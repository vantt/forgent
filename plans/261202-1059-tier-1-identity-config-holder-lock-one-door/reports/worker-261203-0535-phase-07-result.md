feat(identity): confinement read from the OS; config classes sessions by it

# Phase 7 result: confined from the OS

## What changed, per step

1. **Identity function.** `packages/identity/rust/src/proc_tree.rs` gains `confined_by_os() -> Option<bool>` (re-exported from `lib.rs`).
   It reads the process's PID namespace through `fgos_process::facts::pid_ns()` (`/proc/self/ns/pid` compared with the machine's initial namespace id).
   Non-initial namespace: `Some(true)`; initial: `Some(false)`; non-Linux or unreadable link (`unknown`): `None` (no fact).
   **Why a worker cannot fake it from inside:** the bwrap launch gives every worker a fresh PID namespace (`--unshare-pid --as-pid-1`, gate = pid 1).
   A process cannot leave or rename its own PID namespace; unsetting an env variable, editing files or rewriting argv does not change it.
   Unlike `FGOS_CONFINED`, nothing the worker controls feeds the answer. Side effect, named in the specs and changelog: any other namespaced caller
   (a container) is also read as confined, which only hides the machine-private accounts from it.
2. **Session class.** `packages/config/rust/src/session.rs`: `session_class(lookup)` = `class_from(fgos_identity::confined_by_os(), lookup)`.
   The marker is not read when the OS answers (Linux). **Named fallback:** `CONFINED_MARKER` is read only when `confined_by_os()` is `None`
   (non-Linux, or the kernel refused the read); recorded in `docs/platform/config/spec.md` (two existing passages and a dated decision line).
   `src/config/facade.mjs`: `sessionClass()` on Linux reads the PID namespace from the process-facts door (`selfRecord().pidNs`) and compares it with the initial
   namespace id; the marker is the same fallback elsewhere or when the namespace string is not readable.
3. **Proof.** `packages/identity/rust/tests/confined_from_os.rs`: the test binary re-runs itself as a probe, bare (expects `Some(false)`) and inside a real
   `bwrap --unshare-user --unshare-pid --as-pid-1 --dev-bind / / --proc /proc` worker with `FGOS_CONFINED` removed (expects `Some(true)`).
   It skips by name (stderr `skip: confined-from-os: ...`) when `/usr/bin/bwrap` is absent or cannot make a pid namespace inside a nested user namespace
   (same rule as `require_bwrap` in the process crate's test `common`), and also when this process is itself in a non-initial namespace (no unconfined witness).
4. **Docs.** `docs/platform/identity/spec.md` (decision-history line), `docs/platform/config/spec.md` (confinement passages, and the stale home rule at the
   "No home, no global directory" bullet: `HOME`, then `USERPROFILE`, on every platform, read as `OsString`, blank counts as unset, `state_root.rs` is the one rule),
   `changelog.d/261202-1059-confined-from-the-os.md`.

## Verify (real results)

- `cargo fmt --all -- --check`: passes.
- `cargo test -p fgos-identity -p fgos-config --no-fail-fast`: everything passes except two config test files outside my write scope that encode the old marker rule:
  `packages/config/rust/tests/session.rs` (`marker_one_is_confined_and_everything_else_is_unconfined`) and
  `packages/config/rust/tests/machine_view.rs` (`a_project_snapshot_finds_the_global_directory_and_class_from_the_environment_lookup`, injects confinement via the lookup).
  They fail on any Linux host: they inject confinement through the lookup, which Linux now ignores. (In this sandbox they also fail because the sandbox
  itself runs in a non-initial PID namespace, so everything reads confined.)
- **The bwrap proof did not run here.** This worker's sandbox is a nested user namespace and a non-initial PID namespace, so the test took its named skip
  (it passes as a skip, which proves nothing). Run it on the unsandboxed host:
  `cargo test -p fgos-identity --test confined_from_own -- --nocapture` (test target `confined_from_os`) and check stderr has no `skip:` line.
- Node, `scripts/run-tests.mjs test/config/*.test.mjs test/architecture.test.mjs`: first run had 3 failures. The layering one was mine (the facade imported
  `src/native/process-identity.mjs`, an infra module); fixed by reading `nativeDoor().process.selfRecord()` through `door.mjs`. After that, `test/architecture.test.mjs`
  passes and `test/config/facade.test.mjs` has 2 failures, both outside my scope:
  1. "the global directory and the session class are read per call": sets `FGOS_CONFINED=1` to get a confined class (old rule; same cause as the Rust tests above).
  2. "an unset or blank home is refused by id": expects a blank `HOME` to be refused; the one home rule from phase 3 now falls to `USERPROFILE`/counts blank as unset. Not caused by this phase.
  The mutation-census test did not fail in my run (no mutation entry changed by this edit); the lead rebuilds the census later as instructed.

## Needs writes outside scope (not done)

- `packages/config/rust/tests/session.rs`: prove `class_from` (OS fact wins; marker only when `None`).
- `packages/config/rust/tests/machine_view.rs`: the confined case must use `class_from` or an OS fact, not the lookup.
- `test/config/facade.test.mjs` (~60, ~132), `test/runner/provider-capacity.test.mjs` (~66): set the marker to simulate confinement.
- One-door debt: the facade holds the initial PID namespace constant (`pid:[4026531836]`) a second time, because the addon has no config entry that returns the class.
  Clean fix: an addon `config.sessionClass` entry calling `session_class` (`packages/git/node-addon/src/config.rs`, `lib.rs`), then delete the facade decision.
  `src/session-host/head-request.mjs:36` still decides `confined` from the marker in an injected env (its own seam), untouched.
- `packages/git/contracts/mutation-census.v1.json` is not touched, as instructed.
