# Node confinement twins: port and retirement (phase 2)

Date 2026-12-07. Survivor: the Rust twin under `packages/execution/engine/src/confinement/`. Retired: `src/runner/dispatch/confinement/workspace-paths.mjs`, `resources.mjs`, `drivers/bwrap.mjs`.

Impact tool: GitNexus was not callable from this unit; every claim below comes from `rg` over the tree and from tests run, not from a blast-radius query. The blast radius is therefore marked unconfirmed.

## 1. Remaining importers (rg on the post-2108 tree)

| Importer | Imports | Disposition |
|---|---|---|
| `test/runner/dispatch-confinement-credential-hygiene.test.mjs` | `prepareBwrap`, `resolveConfinementResources`, `DEFAULT_SEAT_TIMEOUT_MS` | Driver tests retired; the three `cleanup.mjs` tests stay (cleanup.mjs is not in scope) |
| `test/runner/provider-credential-renewal.test.mjs` | `prepareBwrap(Sync)`, `resolveConfinementResources` | 3 tests retired, rest untouched |
| `test/runner/provider-per-cli-credential-sources.test.mjs` | same | 2 tests retired (`planFor`, `provisionFor` helpers go with them) |
| `test/runner/credential-store.test.mjs` | `DEFAULT_SEAT_TIMEOUT_MS` | 1 test retired |
| `test/run-supervisor/bwrap-driver.test.mjs` | `prepareBwrapSync`, `computeLaunchDigest` | file deleted |
| `test/config/facade.test.mjs` | `CONFINED_MARKER_ENV` | rewired to the driver contract JSON |
| `test/golden-recorders/confinement-driver.recorder.mjs` | `drivers/bwrap.mjs` | bwrap section removed; attestation section stays (attestation-store.mjs is not in scope) |
| `test/golden-recorders/confinement-policy.recorder.mjs` | `resources.mjs`, `workspace-paths.mjs` | deleted (it recorded nothing live once the twins went); `policy.v1.json` and `resources.v1.json` are fixed corpora of `confinement_policy.rs`, README reworded |
| `scripts/lib/mailbox-live-confined.mjs` | `prepareBwrapSync`, `resolveConfinementResources` | moved onto the new host op `prepare-confinement`, see section 5. Not in the plan's list; the 2026-12-07 review missed it |
| Doors `execution-s-node-seam.yaml`, `process-facts-proc.yaml`; `mutation-census.v1.json`; `bwrap.v1.json` note; `test/node-files-baseline.txt` | path names | updated with the deletion (census regenerated with `node scripts/git-one-door-scan.mjs --write-census`) |
| `apps/fgos/src/wiring/unit_run_host/execution.rs`, `policy/mod.rs` | comments only | text, no import |

`cleanup.mjs`, `attestation-store.mjs`, `authority.mjs`: bwrap.mjs imports the first two, and resources.mjs the first; none of them imports one of the three twins, so they stay.

## 2. Function by function (Node, then Rust)

| Node | Rust | Owning proof |
|---|---|---|
| `workspace-paths.mjs`: `WORKSPACE_PATHS_RESOURCE`, `MAILBOX_RECORD_RESOURCE`, `PEER_SESSIONS_RESOURCE` | `policy/workspace_paths.rs` (same names). The driver had a second copy of the last two and of the timeout; it now re-exports the policy ones | `confinement_policy.rs::vocabulary_names_match_what_the_node_originals_export` |
| `validateWorkspacePaths`, `ConfinementPolicyError` | `validate_workspace_paths`, `ConfinementPolicyError` | `workspace_paths_grant_refuses_absolute_climbing_fgos_and_glob_entries_by_name` |
| `resources.mjs`: `DEFAULT_SEAT_TIMEOUT_MS`, `BLIND_HIDDEN_ROOTS`, `MACHINE_PRIVATE_ROOTS`, `SESSION_SOCKET_DIR` | `policy/mod.rs`, `roots.rs` | `vocabulary_names_match...`; **new** `the_default_seat_timeout_is_the_standard_runner_timeout` (Node's `credential-store.test.mjs` pinned the constant to the config standard; nothing in Rust did) |
| `runtimeDirForMask`, `resolveClaudeSocketBase`, `ensureSessionSocketDir`, `createBlindRootsWhenMissing` | `runtime_dir_for_mask`, `resolve_claude_socket_base`, `ensure_session_socket_dir`, `create_blind_roots_when_missing` | `runtime_directory_to_mask_is_xdg_else...`, `claude_socket_base_follows...`, `blind_launch_creates_the_mailbox_directory_owner_only...` |
| `requestIsBlind` | `request_is_blind` (driver) | `confinement_driver.rs::prepare_builds_the_argv...` (blind cases) |
| `ConfinementResourceError`, `canonicalizeAndVerifySubpath`, `isInsideRoot` | `ConfinementResourceError`, `canonicalize_and_verify_subpath`, `is_inside_root` | `a_grant_target_must_stay_inside_its_declared_root...`, `containment_treats_a_root_and_its_children_as_inside...` |
| `resolveWorkspaceGitMetadata` | `resolve_workspace_git_metadata` | `workspace_git_metadata_is_the_checkouts_own_git_directory_or_nothing`, `..._refuses_a_git_file...` |
| `resolveBlindHiddenRoots`, `resolveMachinePrivateRoots` (+ helpers `loginStoreRoots`, `herdrSocketDirOf`, `existingDirectories`) | `resolve_blind_hidden_roots`, `resolve_machine_private_roots`, `login_store_roots`, `herdr_socket_dir_of` | `blind_hidden_roots_list_only_the_roots_that_exist...`, `machine_private_roots_hide_every_listed_root...` |
| `resolveConfinementResources` (+ `mailboxRecordPaths`, `peerSessionPaths`, `launchProgram`, `launchProgramBindBacks`, `ownDispatchDir`, `unredirectedPath`, `ensureRealDir`) | `resolve_confinement_resources` (+ `mailbox_record_paths`, `peer_session_resources`, `launch_program`, `launch_program_bind_backs`, `own_dispatch_dir`, `unredirected_path`, `ensure_real_dir`) and the toolchain-cache resource (`toolchain_cache_resources`, kept intact: cargo, rustup, ort; spec 9.4), which Node never had | `resolver_turns_each_grant_into_the_resources_node_resolved...`, `a_confined_launch_reads_the_owners_cargo_and_rustup_caches_read_only...` |
| `drivers/bwrap.mjs`: `BWRAP_DRIVER_TYPE/VERSION`, `CONFINED_MARKER_ENV` | `bwrap.rs` consts, `BwrapDriver::driver_type/version` | `confinement_driver.rs` (driver contract in `bwrap.v1.json`); the Node-side marker constant in `src/config/facade.mjs` is now pinned to that JSON by `test/config/facade.test.mjs` |
| `validateBwrapConfig` | `validate_bwrap_config` | `the_bwrap_config_has_a_closed_schema` |
| `assessBwrap` (+ `isBlindOnlyOverride`, `hiddenWorkspaceRefusals`, `blindRefusals`, `machinePrivateRefusals`) | `BwrapDriver::assess` (+ same-named private fns) | `assess_refuses_each_control_grant_and_need_it_cannot_enforce_by_name`, `a_workspace_inside_a_machine_private_root_is_refused...`, `a_blind_request_refuses...`, `an_unresolvable_request_carries...` |
| `computeLaunchDigest` | `launch_digest` | `the_launch_digest_names_the_prefix_the_gate_and_the_agent`, `prepare` case `attempt-digest-with-gate` |
| `prepareBwrap` / `prepareBwrapSync`: argv order, pid namespace, GO and request socket bind-back, gate on PATH, run directory under `/tmp`, attempt prefix and digest, env merge | `BwrapDriver::prepare` | `prepare_builds_the_argv_from_resolved_resources_only` over the 18 recorded `prepareCases` (direct, terminal, head host pid space, blind order, GO socket and refusals, request socket and refusals, attempt binds, gate on PATH, resource env); **new** `the_prepared_prefix_puts_the_command_at_pid_1_of_a_fresh_namespace_and_keeps_a_tmp_run_directory_readable` (the Node suite ran the prefix under real bwrap; Rust only compared argv) |
| `provisionSelectedCredential`, `copyHomeFiles`, `credentialError`: store file list wins, per-CLI source, refusal texts, life check with refresh-ahead note, copy | `provision_selected_credential`, `copy_credential_files`, `credential_error` | `the_login_copy_refuses_the_launch_instead_of_starting_a_logged_out_worker`, `a_temporary_private_home_receives_the_logins...`, `copy_makes_owner_only_files...` (credentials.rs). Gap found and closed: **new** `a_launch_judges_the_login_life_against_the_requests_timeout_else_the_default_seat_timeout` (the Rust refusal test used a fake that ignored the timeout) |
| Private home allocation under real ports: owner-only root, `<dispatchId>`, home and intermediate directories, 0600 login copy, `<dispatchId>` removed with its home | `BwrapDriver` over `CleanupHomes` and `copy_credential_files` | **new** `a_private_home_over_the_real_ports_is_owner_only_at_every_level_and_its_settle_removes_the_dispatch_directory` (existing driver tests used a recording fake for homes) |
| `credentialWriteBackOf`, `writeAttemptMarker`, attempt home record | `credentials.write_back_target`, `PrivateHomeHost::write_attempt_marker`, `write_attempt_home_record` | `an_attempt_home_is_marked_for_its_attempt_recorded_beside_it_and_written_back`; record file mode and content: `confinement_cleanup.rs::the_home_port_writes_the_markers...` |
| `providerCapacityForInvocation` applied inside `prepare` | applied once at request build (`request/build.rs`), not inside the driver | `accounts.rs` vectors of `provider_capacity_for_invocation`; the driver test `the_login_copy_refuses...` case `per-cli` |
| `bwrapDriver` object | `impl BackendDriver for BwrapDriver` | `drivers_are_found_by_type_and_unknown_types_are_refused_by_name` |

Result: no Node behaviour was missing in the Rust twin. Four Rust proofs were missing for behaviours Node's tests pinned (rows marked new); all four are added and pass.

## 3. Tests retired or moved

| Retired Node test | Owner now |
|---|---|
| `dispatch-confinement-credential-hygiene`: private home, per-dispatch parent and root owner-only under a 002 umask; codex-home copy owner-only; cleanup removes home and now-empty `<dispatchId>` | `a_private_home_over_the_real_ports_is_owner_only_at_every_level_and_its_settle_removes_the_dispatch_directory` (modes are set explicitly, so they do not depend on the process umask, which a Rust test must not change) |
| same file: leased login still reaches the private home while the machine-private directory is masked | login copy: `a_temporary_private_home_receives_the_logins...`; the mask: `machine_private_roots_hide_every_listed_root...` and the `blind-masks-in-order` prepare case; the copy runs on the host before any mask applies, so no combined test is kept |
| same file: claude login copy with less life than the seat timeout is refused, nothing copied; default timeout when none given | `the_login_copy_refuses_the_launch...` (refusal text, `refresh-ahead` note) + the new timeout test + `a_seat_may_not_start_on_a_login_that_would_refresh_inside_its_home` (the life judgement) |
| `bwrap-driver.test.mjs` (9 tests) | prepare cases `direct-plain`, `terminal-die-with-parent`, `terminal-go-socket`, `terminal-go-socket-outside-runtime-dir`, `terminal-request-socket`, `terminal-request-socket-outside`, `attempt-gate-on-path`, `attempt-digest-with-gate`, `attempt-no-gate-command`; the digest test; the new real-bwrap test for the two live-sandbox tests |
| `provider-credential-renewal`: prepare hands the write-back target of an opted-in attempt home to the host | `an_attempt_home_is_marked_for_its_attempt_recorded_beside_it_and_written_back`, `a_temporary_private_home_receives_the_logins...` (no write-back outside the assignment door) |
| same: a Codex auth.json symlink leaving the home, and a relative Codex home, fail provisioning closed | `copy_makes_owner_only_files_at_the_same_relative_paths_and_refuses_what_escapes` (symlink out of the home), `the_login_copy_refuses_the_launch...` case `codex-home` (relative home) |
| `provider-per-cli-credential-sources`: provisioning copies the pi store for a pi launch and the codex store for a codex launch; a launch whose CLI the account declares no store for is refused | `accounts.rs` `provider_capacity_for_invocation` vectors (store key picks the source), `a_temporary_private_home_receives_the_logins...` (declared files copied), `the_login_copy_refuses_the_launch...` case `per-cli` (refusal text) |
| `credential-store`: the seat timeout a launch falls back to is the standard runner timeout | `the_default_seat_timeout_is_the_standard_runner_timeout` |
| `facade`: marker variable equals the driver's | same test, now reading `bwrap.v1.json` `driver.confinedMarkerEnv` (which `confinement_driver.rs` pins to `bwrap::CONFINED_MARKER_ENV`) |

## 4. Rust changes of this phase

- `driver/bwrap.rs` re-exports `DEFAULT_SEAT_TIMEOUT_MS`, `MAILBOX_RECORD_RESOURCE`, `PEER_SESSIONS_RESOURCE` from `policy` instead of defining a second copy (one door).
- Four new tests, listed above, in `confinement_driver.rs` and `confinement_policy.rs`. Nothing weakened.

## 5. Decision: a thin execution op for the live mailbox harness (RUL104: owner confirmed 2026-12-07)

Date 2026-12-07, taken by the coordinator after this report's first version named the blocker. `scripts/lib/mailbox-live-confined.mjs` (proof `test/scripts/mailbox-live-confined.test.mjs`, 9 tests under real bwrap, used by every confined live mailbox suite) built its bwrap argv with the Node twins, and no Node door reached the Rust driver's prepare. Options were (a) a thin op over the existing prepare, or (b) retiring the harness. Taken: (a).

- What it is: host execution op `prepare-confinement`, `{ resolve, request, backend? }` in, `{ invocation, claims, bwrapPrefix, agentArgv, launchDigest, providerCapacity, credentialWriteBack }` out (`apps/fgos/src/wiring/execution_routes.rs`, contract `execution-routes.v1.json`). It calls the existing `PolicyResolver` and `BwrapDriver::prepare` (now built by one function, `bwrap_driver()`, which `drivers()` also uses) and starts nothing. No new policy and no new behaviour.
- Node side: `executionOpSync` and `prepareConfinementInHost` in `src/native/execution-door.mjs`. The call is synchronous because the harness is; it shares the answer judging (`judgeAnswer`, `resultOf`) with the asynchronous `executionOp`, so there is one framing reader. The addon cannot carry it: it never links the engine (door "the Node addon never links the Execution engine").
- Proof: `prepare_confinement_op_tests` in `execution_routes.rs` (one op test); the existing 19 tests of `test/scripts/mailbox-live-confined.test.mjs` now run through it under real bwrap and pass.
- Cost of being wrong: the op is one function and one contract entry; reverting it means reverting this commit and restoring the three Node files from history.
- **RUL104: the owner confirmed the op on 2026-12-07.** It is a new verb on an existing route, added only because a live caller needed it.

Deleted in this step: the three twins, `confinement-policy.recorder.mjs`. Updated: both door yaml files (the `drivers/bwrap.mjs` allowance in `process-facts-proc.yaml` is gone; the seam row counts the sync spawn and names the harness as a caller; the Node-closure row lowers the harness count to 1), `mutation-census.v1.json`, `bwrap.v1.json` note, `test/node-files-baseline.txt`, the citation-drift baseline and the spec pointers (`agent-confinement`, `config`, `agent-mailbox`, `runner`).
