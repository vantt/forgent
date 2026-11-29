# Head own-verbs verification

Status: **closed at the owning test boundaries; E13 fixed-with-test**. All three verification suites pass with the test harness built and an isolated writable state root. Fresh-head live verification remains phase 7; this report does not claim the live part of AC8.

## Rows

| Row | Result | Evidence |
|---|---|---|
| p-5a6z5fuoq2: shell injects `--dir` | Closed-with-evidence at the shell boundary; live check deferred | Existing `inside a confined head the fgos function passes the call through without adding --dir, and outside one it still adds it` test passes. `scripts/fgos-shell-integration.sh` already sets `has_dir=1` when `FGOS_HEAD_REQUEST_SOCKET` is nonempty. No production change needed. |
| p-dbh2oykqk5: lead gets `verb-not-granted` | Closed-with-evidence at the argv window; live check deferred | Added `a_leads_coordination_help_and_friction_record_are_forwarded_not_asked` in `packages/session-host/rust/tests/forwarder.rs`: both return exactly `Planned::Run(original argv + --json)`, not Ask or refusal. Existing raise-kind and recipient restrictions remain green. No grant widening or production change needed. The backlog already records successful raises after restarting the old leads. |
| E13: worktree contains untracked `.fgos/installation` | **Fixed-with-test** | `run_verb` resolves the authoritative root through `fgos_git::main_checkout_root`. `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` uses a real linked checkout and a freshly built real host: the event lands in the project's Git-common event store, and the untracked installation bytes, directory contents and worktree status stay unchanged. The same proof fails with the old cwd and reproduces `host-output-unreadable`. |

## E13 reproduction and cause

A temporary, real Git main checkout with an empty initial commit and a detached linked worktree was created at `/tmp/fgos-own-verbs-Em9cBR`. Only the worktree initially carried `.fgos/installation/`, untracked. The probe used `/home/vantt/projects/forgent/target/debug/fgos` (an existing host binary, not rebuilt by this phase), with this argv:

```text
supervisor raise --kind probe-invalid-kind --ref plan:probe --reason probe --json
```

The intentionally invalid kind prevents recording a real coordination event when admission succeeds:

- Main checkout: exit 4, `unsupported coordination kind: probe-invalid-kind [bad-event]`.
- Linked worktree: exit 4, `"supervisor" refused: ... is a linked worktree whose .fgos/ ... is a real but disconnected snapshot ...`; the CLI also records an invocation fault under the temporary worktree.
- Same worktree with `FGOS_CONFINED=1` and a nonexistent `FGOS_HEAD_REQUEST_SOCKET`: `request-socket-unavailable`, not disconnected-store. This confirms the client forwards before admission. This was a boundary probe, **not** a fresh-head/socket end-to-end test.

Source tracing before the repair explained why the host side encountered that guard:

1. `apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, `open`: `OpenAttempt.cwd` is `request.working_checkout()`, which is the shaper worktree when `workdir` is present.
2. `packages/run-supervisor/rust/src/head_request.rs`, `HeadRequests::from_envelope`: `Config.cwd` is read from `envelope["cwd"]`.
3. `forward` supplies that cwd to the argv validator; `forward_exec` calls `run_verb`.
4. `run_verb` executes the host with `.current_dir(&cfg.cwd)`. It does not resolve the main/project checkout for forwarded state verbs.
5. `packages/git/rust/src/store_admission.rs`, `admit_store_access_with`: a mutating invocation without explicit `--dir`, with an existing `.fgos`, from a linked worktree is refused. This is an intentional safety guard, not evidence that the permission row is absent.
6. `forwarder::read_answer` maps this unrecognized non-JSON refusal to `host-output-unreadable`, matching E13's wrapper.

Prior art: `e964df713c` introduced the shaper workdir; `06808bf799` links its installation through the existing installation door. Linking only `.fgos/installation` does not make a state write from the worktree pass the disconnected-store guard. `8f0079b01b` and `29929be463` already address redundant `--dir` at the confined client/shell; reintroducing a caller-controlled root flag would not repair host cwd ownership.

## Repair in the authorized widened footprint

- `packages/run-supervisor/rust/src/head_request.rs`: restore `run_verb`'s documented project-root contract with Git's existing disk-only main-checkout resolution, including its reciprocal worktree registration checks. Invalid topology refuses rather than falling back; a non-repository project retains its cwd. No caller-controlled flag, permission-table change or admission bypass was added.
- `Config.cwd` remains the working checkout. The separate `session save` and release-check paths are unchanged, and their existing owning proofs pass.
- `packages/run-supervisor/rust/tests/head_request.rs`: the real socket/host/store proof initializes an isolated machine identity and private event-store lock directories, following existing fixture requirements. It builds `fgos` via Cargo and reads Cargo's executable artifact rather than relying on an installed release. This adds a test build prerequisite, not a production dependency.
- Directly traced callers of `run_verb`: `forward_exec`, `ask_owner`, release host calls, and `route_request`. All spawn the host against the project root; none replaces the working checkout used by save/check operations. Risk is confined to host cwd selection, with existing transport, permissions, save and release proofs retained.

## Verification

- `cargo test -p fgos-run-supervisor --test head_request`: **PASS**, 68 passed, 0 failed/ignored. Environment: `FGOS_STATE_ROOT` points at a fresh temporary writable directory; prerequisite `cargo build -p fgos-run-supervisor --example internal_harness` completed.
- The first unprepared run was **not green**: 62 passed, 6 failed. Five failures came from the inherited read-only state root; the remaining failure was the absent `internal_harness` artifact. With writable state alone, 67 passed and only that missing-artifact proof failed; building the harness made all 68 pass. No production checks or assertions were bypassed.
- Regression red/green: temporarily restoring `.current_dir(&cfg.cwd)` makes the new real-host proof fail with E13's exact disconnected-snapshot / `host-output-unreadable` refusal; restoring the repair makes it pass.
- `node --test test/scripts/fgos-shell-integration.test.mjs`: **PASS**, 25 passed, 0 failed/skipped.
- `cargo test -p fgos-session-host --test forwarder`: **PASS**, 25 passed, 0 failed/ignored.
- `rustfmt --edition 2021` on the three changed Rust files: completed; no unrelated formatting changes.
- Impact-analysis capability: configured but unavailable (`tool.missing`, GitNexus); blast radius is not independently confirmed. Direct callers and the shared Git topology door were cross-checked in source.

Review: self-review confirms no grants, admission rules, write/save paths or release-check selection changed; all existing head-request proofs remain. No independent reviewer was available in this assignment. Full workspace gates were not run; integration and live heads remain with the lead/phase 7. No staging or commit was performed. `git diff --check` passed. `mdview open` was attempted and refused by a read-only database; no preview URL was produced.

Scope follow-up for the integrator: the repository requires a changelog fragment for this user-visible repair. `changelog.d/261129-0910-forwarded-state-project-root.md` is outside this assignment's write scope and was not written; it is listed in the result claim's `needsWrites`. Suggested bullet: “- Fixed: confined heads forward state commands against the authoritative project checkout, so an untracked worktree installation no longer blocks coordination events; save and release-check worktree semantics are unchanged.”
