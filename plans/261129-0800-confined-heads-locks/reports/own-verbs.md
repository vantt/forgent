# Head own-verbs verification

Status: **closed at the owning test boundaries; E13 fixed-with-test**. All three verification suites pass with the test harness built and an isolated writable state root. Fresh-head live verification remains phase 7; this report does not claim the live part of AC8.

## Rows

| Row | Result | Evidence |
|---|---|---|
| p-5a6z5fuoq2: shell injects `--dir` | Closed-with-evidence at the shell boundary; live check deferred | Existing `inside a confined head the fgos function passes the call through without adding --dir, and outside one it still adds it` test passes. `scripts/fgos-shell-integration.sh` already sets `has_dir=1` when `FGOS_HEAD_REQUEST_SOCKET` is nonempty. No production change needed. |
| p-dbh2oykqk5: lead gets `verb-not-granted` | Closed-with-evidence at the argv window; live check deferred | Tightened the owning `a_raise_names_only_the_coordination_event_kinds` proof in `packages/session-host/rust/tests/forwarder.rs` to require exactly `Planned::Run(original argv + --json)` for lead/supervisor raises. The new `a_leads_friction_record_is_forwarded_not_asked` owns only friction forwarding, with the same exact Run assertion. Existing raise-kind and recipient restrictions remain green. No grant widening or production change needed. The backlog already records successful raises after restarting the old leads. |
| E13: worktree contains untracked `.fgos/installation` | **Fixed-with-test** | `HeadRequests::from_envelope` reads the absolute `session.projectRoot` (falling back to `cwd` when absent), and `run_verb` uses that recorded authority, matching the Node route without a Git topology walk. `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` exercises the envelope reader with both top-level and nested project roots, a real linked checkout, and the prebuilt real host artifact. It observes the host cwd, verifies the coordination event in the project's Git-common store, and preserves the untracked installation bytes, directory contents and worktree status. Restoring the Git-top-level lookup fails the nested-root cwd assertion. |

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

- `packages/run-supervisor/rust/src/head_request.rs`: use the same authority as the Node route, `envelope.session.projectRoot ?? envelope.cwd`. The envelope reader requires a supplied project root to be absolute and carries it separately from the working checkout into `run_verb`. Git's top level cannot identify a nested project's `.fgos`, so the earlier topology lookup was removed. No caller-controlled flag, permission-table change or admission bypass was added.
- `Config.cwd` remains the working checkout. The separate `session save` and release-check paths are unchanged, and their existing owning proofs pass.
- `packages/run-supervisor/rust/tests/head_request.rs`: the real socket/host/store proof initializes an isolated machine identity and private event-store lock directories, following existing fixture requirements. Like the suite's harness artifacts, it resolves the prebuilt `fgos` relative to the test executable; build it before testing with `cargo build -p fgos --bin fgos`. The test never invokes Cargo. A transparent launcher records cwd and execs that real host: the shared Git event log alone cannot distinguish a nested project's invocation root. The envelope-invalid proof also rejects a relative project root; existing envelope transport coverage retains the missing-root fallback.
- Directly traced callers of `run_verb`: `forward_exec`, `ask_owner`, release host calls, and `route_request`. All spawn the host against the project root; none replaces the working checkout used by save/check operations. Risk is confined to host cwd selection, with existing transport, permissions, save and release proofs retained.

## Verification

- `cargo test -p fgos-run-supervisor --test head_request`: **PASS**, 68 passed, 0 failed/ignored. Environment: `FGOS_STATE_ROOT` points at a fresh temporary writable directory; prerequisite `cargo build -p fgos-run-supervisor --example internal_harness` completed.
- The first unprepared run was **not green**: 62 passed, 6 failed. Five failures came from the inherited read-only state root; the remaining failure was the absent `internal_harness` artifact. With writable state alone, 67 passed and only that missing-artifact proof failed; building the harness made all 68 pass. No production checks or assertions were bypassed.
- Review regression red/green: temporarily restoring Git's main-checkout lookup makes the real-host proof fail for the nested project (`host-cwd` is the Git top level rather than its `project/` directory); restoring the envelope root makes it pass. The earlier cwd regression reproduced E13's disconnected-snapshot / `host-output-unreadable` refusal.
- `node --test test/scripts/fgos-shell-integration.test.mjs`: **PASS**, 25 passed, 0 failed/skipped.
- `cargo test -p fgos-session-host --test forwarder`: **PASS**, 25 passed, 0 failed/ignored.
- `rustfmt --edition 2021` on the three changed Rust files: completed; no unrelated formatting changes.
- Review rerun: `cargo test -p fgos-run-supervisor --test head_request 2>&1 | tail -20`: **PASS**, 68 passed; `cargo test -p fgos-session-host --test forwarder 2>&1 | tail -10`: **PASS**, 25 passed. Host built beforehand with `cargo build -p fgos --bin fgos`; writable isolated `FGOS_STATE_ROOT` supplied for the suites. The initial inherited-state run had 5 read-only-state failures (63 passed), corrected by the fixture environment, not a production bypass.
- Impact-analysis capability: configured but unavailable (`tool.missing`, GitNexus); blast radius is not independently confirmed. Direct callers were cross-checked in source; the repair no longer depends on Git topology.

Review: self-review confirms no grants, admission rules, write/save paths or release-check selection changed; all existing head-request proofs remain. No independent reviewer was available in this assignment. Full workspace gates were not run; integration and live heads remain with the lead/phase 7. No staging or commit was performed. `git diff --check` passed. `mdview open` was attempted and refused by a read-only database; no preview URL was produced.

Scope follow-up for the integrator: the repository requires a changelog fragment for this user-visible repair. `changelog.d/261129-0910-forwarded-state-project-root.md` is outside this assignment's write scope and was not written; it is listed in the result claim's `needsWrites`. Suggested bullet: “- Fixed: confined heads forward state commands against the authoritative project checkout, so an untracked worktree installation no longer blocks coordination events; save and release-check worktree semantics are unchanged.”
