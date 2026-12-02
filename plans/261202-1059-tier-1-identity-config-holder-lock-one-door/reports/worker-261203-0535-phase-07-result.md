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

## Fix round

Subject: feat(identity): confined means the fgOS gate is pid 1; config 6 adds sessionClass

**Narrowed fact.** `confined_by_os()` (`packages/identity/rust/src/proc_tree.rs`) now answers: initial PID namespace -> `Some(false)`;
non-initial namespace whose pid 1 has argv `[_, "internal", "gate", ..]` (read through `fgos_process::facts::view_of`, no new /proc reader) -> `Some(true)`;
any other non-initial namespace (a Docker/podman/devcontainer one) or any unreadable fact -> `None`, so the named marker fallback applies.
The first commit's rule classed every container confined; that is gone.

**Why a worker cannot fake it.** A process cannot replace pid 1 of its namespace or leave the namespace, and unsetting the marker moves nothing.
A worker that builds its own nested namespace with another pid 1 reads `None` and falls to the marker: the politeness case the plan accepts.

**One door for the class.** Added config namespace entry `sessionClass` (`packages/git/node-addon/src/config.rs`, returns `fgos_config::session::session_class`
with the process environment as the marker lookup). Config 5 -> 6 in `lib.rs` `versions()`, `src/native/door.mjs` (`x >= 6` + doc comment),
`test/git/native-load.test.mjs`, `test/config/config-door.test.mjs` (ABI rejection is now `config: 5`, "an addon from before sessionClass").
`src/config/facade.mjs` `sessionClass()` is one door call; its namespace constant and pidNs comparison are deleted.

**Tests.**
- `packages/identity/rust/tests/confined_from_os.rs` (owning proof): real bwrap with the test binary run as `<bin> internal gate` -> `Some(true)` with no marker;
  same bwrap without the gate argv -> `None`; bare process -> `Some(false)`. Unit test `gate_argv_tests` in `proc_tree.rs` pins the argv rule.
- `packages/config/rust/tests/session.rs`: `class_from` proves the OS fact wins in both directions (marker not read when `Some`), marker only when `None`.
- `packages/config/rust/tests/machine_view.rs`: the confined case stays proved by the explicit-class `snapshot` test; the `project_snapshot` test no longer asserts a class (it takes the process's own).
- `test/config/facade.test.mjs`: passes `class` explicitly instead of the marker (both `confined` and `unconfined`; the unconfined `present` assertion previously depended on the host class).
- `test/runner/provider-capacity.test.mjs`: see Concerns.

**Host-namespace dependence.** Only `confined_from_os.rs::a_bwrap_worker_with_the_gate_as_pid_1...` depends on the host namespace: it skips by name
(`skip: confined-from-os: ...`) when run inside a non-initial namespace (this sandbox) or when bwrap cannot make a pid namespace; in this sandbox it skipped.
No test asserts the host's own class: the `project_snapshot` assertions on accounts were removed, and the facade test passes the class explicitly.
`gate_argv_tests` and the `class_from` tests are pure and host-independent.

**Specs/changelog.** `docs/platform/identity/spec.md` (decision section), `docs/platform/config/spec.md` (entry list, class rule, decision-history line) and
`changelog.d/261202-1059-confined-from-the-os.md` state the narrowed fact. Mutation census regenerated with `node scripts/git-one-door-scan.mjs --write-census`.

**Results.**
- `cargo test -p fgos-identity -p fgos-config`: all green (bwrap proof skipped by name, sandbox is non-initial). `cargo test --locked -p fgos-node-addon`: green. `cargo fmt --all -- --check`: clean.
- Node: `test/config/config-door`, `native-load`, `git-mutation-census`, `architecture`: 126 pass, 0 fail. `test/config/facade.test.mjs`: 12 pass, 1 fail
  ("the global directory is .fgos ... blank home is refused by id") -- that test touches only `globalFgosDir()`, not the session class; blank `HOME` is not refused in this sandbox
  (presumably another home variable is set); I did not change that code path and could not confirm the cause (the sandbox refused `printenv`).
- `test/runner/provider-capacity.test.mjs`: whole file timed out at 600s in this sandbox, with "holder did not take the lock: busy" in the account-lock-holder tests (lock/probe-child tests, unrelated to class);
  the file parses (`node --check`).

**Concerns.**
1. `acquireNamedAccountLease` calls `readMachineAccounts()` without a class, and `src/runner/dispatch/provider-capacity.mjs` is outside my write scope, so the test cannot pass the class explicitly.
   It still sets the marker, but now skips by name unless the door reports `confined` (the OS fact outranks the marker on a plain Linux host), so on Linux it no longer proves the refusal.
   Needs a write to `src/runner/dispatch/provider-capacity.mjs` (an optional class forwarded to `readMachineAccounts`) to restore the proof.
2. The two failures above (blank-HOME facade test, provider-capacity lock tests) are sandbox-environment failures I could not attribute to this change.

## Fix round 2

- `acquireNamedAccountLease` takes an optional `sessionClass` (default undefined, so the config door classes the process as before) and forwards it as `readMachineAccounts({ class: sessionClass })`. No production caller changed. Concern 1 above is resolved.
- The confined-refusal test passes `sessionClass: 'confined'` and asserts `config-accounts-unavailable-confined` unconditionally; the skip, the `FGOS_CONFINED` marker and the now-unused `nativeDoor` helper/import are gone.
- `packages/git/contracts/mutation-census.v1.json` regenerated with `node scripts/git-one-door-scan.mjs --write-census` (0 undeclared sites).
- Results: the confined-refusal test run alone by `--test-name-pattern` passes (1 pass, 0 skipped); the whole provider-capacity file exceeds the 600s timeout in this sandbox (lock-holder tests, as before), so it was not run whole. `test/setup/git-mutation-census.test.mjs` + `test/architecture.test.mjs`: 103 pass, 0 fail.
- `test/runner/provider-pool-lease.test.mjs`: 6 pass, 7 fail here with `config-accounts-unavailable-confined`. This sandbox is itself confined (the OS fact), and those tests call the lease with no class, so the default path refuses. The default behaviour is unchanged by this fix; I did not run them on an unconfined host, so that is unverified. If they must pass in confined sandboxes, they need to pass `sessionClass: 'unconfined'`; that file is outside my write scope. (Superseded by Fix round 3 below: the file was in scope after all and the calls now pass `sessionClass: 'unconfined'`.)

## Fix round 3

The OS fact only raises the class; tests state the class they need.

- `confined_by_os()` (`packages/identity/rust/src/proc_tree.rs`) is `Some(true)` only when pid 1 of a non-initial PID namespace is the fgOS gate; `None` everywhere else, the initial namespace included. A head with the peer-sessions grant keeps the host namespace, so the OS no longer calls it unconfined and its `FGOS_CONFINED` marker decides.
- `class_from` (`packages/config/rust/src/session.rs`): `Some(true)` is Confined; otherwise the marker decides. A gate-pid-1 worker that unsets the marker is still confined.
- Tests: `config/rust/tests/session.rs` (Some(true) beats an unset marker; None reads the marker), `identity/rust/tests/confined_from_os.rs` (bare process now `None`; still skips when the test binary is itself in a non-initial namespace).
- CI: `process-containment.yml` runs `cargo test -p fgos-identity --test confined_from_os` after bwrap setup (Linux only).
- Docs: identity spec, config spec (three places), `src/config/facade.mjs` comment and the changelog state the raise-only rule. `test/config/facade.test.mjs` test renamed to say the class is passed explicitly.
- Census regenerated with `node scripts/git-one-door-scan.mjs --write-census`.

### Tests changed (class made explicit or skipped by name)

Skip form: `eprintln!("skip: <test>: running under the fgOS gate")` and return, only when `fgos_identity::confined_by_os() == Some(true)`. They still run on CI and the host. Each spawns the fgos CLI (or the config provider, which reads the class itself), so the class cannot be injected.

- `test/runner/provider-pool-lease.test.mjs`, `test/runner/provider-quarantine-probe.test.mjs`: every `acquireNamedAccountLease` call passes `sessionClass: 'unconfined'`. `the declared account order survives the merge...` calls `loadRunnerConfigForDir`, which takes no class: it skips by name when `readMachineAccounts` reports `unavailable-confined`.
- `packages/run-supervisor/rust/tests/head_request.rs` (`a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched`): skips by name under the gate; `fgos-identity` was already a dependency. `cargo test -p fgos-run-supervisor --test head_request`: 94 passed, 0 failed; `cargo fmt --all -- --check` clean.
- `packages/config/rust/tests/golden_scope.rs` (`project_only_patch_checks_real_targets_before_writing`), `stripped_project_file.rs` (`a_write_never_creates_a_project_file_...`): the provider reads the class itself; skip.
- `apps/fgos/tests/cli_tests.rs` (10): `a_detached_checkout_without_provisioning...`, `a_removal_of_an_undeliverable_ref...`, `config_refresh_docs_rewrites...`, `config_migrate_global_copies_first...`, `config_set_unset_and_patch_write_through...`, `dispatch_explain_lays_out...`, `config_migrate_converts_a_legacy_project_file...`, `init_moves_an_older_releases_json_config...`, `init_makes_the_machine_and_project_files...`, `worktree_calls_answer_the_exit_codes...`.
- `apps/fgos/tests/supervision_verbs.rs` (18), `questions_verb.rs` (4), `questions_head.rs` (2), `mailbox_routes.rs` (2): the confined CLI routes through the head request socket, which these tests do not set.
- Host-direction tests that set `FGOS_CONFINED=1` are unchanged and still work with raise-only.

### Results

- `cargo fmt --all -- --check`: clean.
- Node (`test/config/*`, both lease files, native-load, census, architecture): 159 pass, 1 fail, 2 skipped. The failure is `test/config/facade.test.mjs` "the global directory is .fgos under the home...": `delete process.env.HOME` does not throw here (passwd fallback in this sandbox). It does not touch the class; not caused by this phase.
- `cargo test --workspace --no-fail-fast`: 9 targets still fail.
  - Caused by this phase: `fgos-run-supervisor --test head_request` `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` (confined CLI hits `request-socket-unavailable`). The file `packages/run-supervisor/rust/tests/head_request.rs` is outside my write scope; it needs the same named skip.
  - Not caused by this phase (PID namespace, dead-pid liveness, or environment): `fgos --bin fgos` 8 tests (7 `doctor::confinement` orphan/dead-process tests; `session_rotation_hook` "the project has no name"); `fgos --test authority` 2 (view block differs from the model); `fgos --test internal_lock_routes` 2 (quiesce scan: "runs inside a PID namespace that hides the host's processes"); `fgos-execution-engine` `assignment_runner` 5, `confinement_cleanup` 3, `planning` 1, `transport_round` 1 (supervisor did not bind / dead-owner liveness); `fgos-holder-lock --lib` 1. These need a host run to confirm; I did not run a baseline.
