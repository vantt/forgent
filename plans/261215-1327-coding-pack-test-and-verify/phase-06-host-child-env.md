# Phase 6 — Host child env constant and `--` ordering

> Re-plan 261217: shrunk. Harden deleted the recursion guard (no Rust user of `RECURSION_GUARD_VAR` remains), and there is no `child_exec.rs`: `child_env.rs` holds `HOST_BIN_VAR` and `scrub_host_set` removes only `FGOS_HOST_BIN`; `pack_exec.rs` and the pack's `host.rs` use the constant; `--dir` before `--` and the sub-less verb case stay.

Wave 1. Depends on Plan 2 landed (`apps/fgos/src/{child_exec.rs,pack_exec.rs}` exist). One implementer. Small.
<!-- Updated: Rebase on harden-next-round 2026-12-15 --> Line numbers below are the harden end state (`plan/harden-next-round` `f46d942c4a`
∪ `plan/harden-next-round-side` `d59cfa87d6`); re-check them on main at start.

## Context links
- `apps/fgos/src/legacy_exec.rs:36` (`RECURSION_GUARD_VAR = "FGOS_RUST_HOST_RECURSION_GUARD"`), `:290-311`
  (`payload_command`: guard, `FGOS_HOST_BIN`, `PINNED_ROOT_ENV`); Plan 2 phase 6 moves this into
  `host_child_command` in `child_exec.rs`
- `scripts/lib/git-addon-stage.mjs:306-318` (`ensureHostBin` reuses any `FGOS_HOST_BIN`) — why the pack must not pass
  the host-set variables to the project's runner, cargo or verify checks
- `apps/fgos/src/routing.rs:202,937` (flag checks stop at `--`; were `:192,906` before harden `2a167d7ad7`); Plan 2 phase 6 req 3 (pack lane appends
  `--dir <resolved root>` "when the caller gave none")

## Requirements
1. <!-- Updated: Red Team 2026-12-15 --> Move the constant down (design principle 2): `packages/host-runtime/rust/src/child_env.rs` with
   `pub const RECURSION_GUARD_VAR`, `pub const HOST_BIN_VAR = "FGOS_HOST_BIN"`, and
   `pub fn scrub_host_set(cmd: &mut std::process::Command)` removing exactly those two. The pinned state root is
   **never** removed (red team R5: the host keeps a caller's pin, `legacy_exec.rs:300-306`, and a nested `fgos` must
   resolve the same root and the same `full-suite` lock). Who scrubs: the pack's `cargo` child (Rust tests that start
   `fgos` must not see a guard or a foreign host) and Node runner child; verify checks are **not** scrubbed (a nested
   `fgos coding …` from a check is a nested call by design).
   `apps/fgos` imports the moved constant; the old definition is deleted. Users in the harden end state (named, not
   "found later"): `legacy_exec.rs:36,40,43,296,534` (definition + uses), `invocation_doors.rs:15,108,237,1154`,
   `wiring/gateway_control.rs:19,117,1355` (harden `3e784ff4b7` deleted the gateway runner endpoints but kept this
   file), plus `child_exec.rs` after Plan 2. Test literals `"FGOS_RUST_HOST_RECURSION_GUARD"` in
   `apps/fgos/tests/cli_tests.rs` and `packages/distribution/rust/src/agent_hooks.rs:2274,3540,3577` stay as written
   (a test asserts the wire name; distribution has no host-runtime edge for one constant).
2. Pack lane: insert `--dir <root>` before the first `--` token of the forwarded argv (or append when there is none);
   a caller-given `--dir` before `--` keeps today's behaviour; a `--dir` after `--` is runner text and does not count.
3. <!-- Updated: Red Team 2026-12-15 session 2 --> Plan 2 phase 6 req 3 builds the call's route descriptor with
   `subcommands: true` and `subcommand_flags` from the pack entry's per-sub `parameters`; `fgos coding verify` has no
   sub. Check at start that the landed pack lane takes a verb's own `parameters` when the entry has no `subcommands`
   (and that its flag check stops at `--`, so runner args such as `--test-concurrency` pass). If not, the fix is here,
   in `pack_exec.rs` (already owned), with one case in `pack_route.rs`:
   `a_pack_verb_without_sub_verbs_checks_its_own_parameters`.

## Owned files
- Create: `packages/host-runtime/rust/src/child_env.rs`; Modify: `packages/host-runtime/rust/src/lib.rs`,
  `apps/fgos/src/legacy_exec.rs`, `apps/fgos/src/child_exec.rs`, `apps/fgos/src/pack_exec.rs`,
  `apps/fgos/src/invocation_doors.rs`, `apps/fgos/src/wiring/gateway_control.rs` (import line only),
  `apps/fgos/tests/pack_route.rs`
- If harden phase 5q ("Release ships without Node", parked at the read commits; it shrinks `legacy_exec.rs` to the
  payload locator) has landed by the start, move the constant from wherever 5q left it; the requirement is unchanged.

## Tests
- `child_env::tests::scrub_removes_the_guard_and_the_host_bin_and_nothing_else`.
- `pack_route.rs`: extend Plan 2's argv-forwarding case:
  `the_resolved_root_is_passed_before_double_dash_so_runner_args_reach_the_pack_unchanged` (stub pack echoes argv).

## Verify
```bash
cargo test -p fgos-host-runtime child_env::
cargo test -p fgos --test pack_route
```

## Done when
- One definition of the guard name; pack argv after `--` reaches the pack byte-for-byte.
