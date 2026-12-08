# Cage loosen (phase 3)

Date: 2026-12-07 (Asia/Saigon). Code: `packages/execution/engine/src/confinement/policy/resolver.rs`
(`head_cargo_target_resource`), `.../cleanup/probes/ports.rs` (production `PolicyResolver` reads the head role).
Proof: `tests/confinement_policy.rs`, test
`a_head_gets_one_writable_cargo_build_directory_per_role_beside_the_worktrees_never_inside_the_project_state`.
Spec: `docs/platform/agent-confinement/spec.md` section 9.5 (new) and the section 14 pointer.

## Fix per cause (from `cage-diagnosis.md`)

| Cause | Mark | Fix |
|---|---|---|
| A. no writable cargo build directory | role's own space | New resource `head-cargo-target` (no grant, like `toolchain-cache`; session launches only). Bind read-write on `<project>-worktrees/targets/head-<role>` and the same resource sets `CARGO_TARGET_DIR` to it. Sits after `toolchain-cache`; `CARGO_HOME`, `RUSTUP_HOME`, `ORT_LIB_PATH` entries untouched. |
| B. size and location | shapes A | Real disk beside the worktrees (not `/tmp` tmpfs, not the private home which dies per attempt, not `.fgos`/`.git`/release). Keyed by `session.role`, not by attempt or generation, so it stays warm across rotations. Distinct from `~/.cache/forgent-cargo-target` and the land target by construction and by assertion. Role is flattened to `[A-Za-z0-9-_]`; created component by component with no symlink followed; a path that lands in a machine-private root, confinement root, `.fgos` or `.git` yields no resource. |
| C. npm cache, TMPDIR, masked binary | not reproduced | Nothing added (diagnosis: no npm cache or TMPDIR change needed). |
| D. worktree artefacts | not cage causes | Nothing. |

Proof is one test (behaviours kept together because they share one fixture): writable mount on its own path with
`CARGO_TARGET_DIR` set; not inside `.fgos`, `.git`, the release state dir, nor equal to the owner's or land target;
same directory on the next attempt, another per role, none without a role, hostile role flattened under `targets/`.
Verify run, all green: `cargo test -p fgos-execution-engine --test confinement_policy --test confinement_driver --test confinement_request` (24 + 33 + 11).

## friction / mail / questions rows

Diagnosis already covered them: `friction record`, `mailbox send`, `questions answer` are forwarded by
`confined_head_call` over the request socket (host writes outside the cage); backlog `p-ndortdckid`, `p-ia2v33b54u`,
`p-btxvtb34u3` are `done` on main. No code change here; not re-proven live (see live rows).

## Window jobs left for plan 261124-0004

None. Nothing the declared verify commands need requires `.fgos` writable.

## Eviction

No new mechanism. The directory sits where `fgos worktree targets` already lists lane targets
(`<worktrees>/targets/<lane>`), as lane `head-<role>`; `fgos worktree targets --reap` (closed lane, no process using
it, `cargo clean --target-dir`) therefore removes it. Cost: a reap makes the head build cold again; there is no
size budget (a cold workspace debug build is about 46 GB), the budget trim only covers land/release/seat targets.
Open item for the owner: whether `head-*` targets should get a trim budget like the shared targets, and whether
`--reap` should keep them (today it reaps them when idle). Not done, per "no new mechanism".

Known edge: the path derives from the parent of `fgosDir`. A head started from a linked worktree's own `.fgos`
would get `<worktree>-worktrees/...`; heads run in the main checkout (spec 13.4), so this is not reached today.

## RUL104 candidate: the in-cage `mailbox-record` bind looks removable (NOT removed)

Evidence:
- Spec 13.5: the head's mailbox registers through the host (`session bind` over the request socket) and the hook
  drains with `mailbox inbox --claim` forwarded over `FGOS_HEAD_REQUEST_SOCKET`; the spec already says the write bind
  "stays until plan 261124-1853 moves the bind".
- Diagnosis: `mailbox send` rows are `allow` with policy `forward` (shaper, supervisor, secretary), executed by the run
  supervisor outside the sandbox, so the in-cage bind is not what makes send work.
- Surface to change if removed: `requirement_of` in `transport_round/session_attempt.rs` (the `grant.mailbox` branch),
  `MAILBOX_RECORD_RESOURCE` use in `confinement/driver/bwrap.rs` (allowed list, line ~779) and `policy/resolver.rs`
  (`mailbox_record_paths`, `touch_lock_file`), `confinement/policy/workspace_paths.rs`, the `mailbox: true` field of
  head grants, vectors in `contracts/transport-round/session-attempt.v1.json` and
  `contracts/confinement-policy/resources.v1.json`, `tests/transport_round.rs`; it also shrinks the accepted
  consequence "that head can write every session's mailbox record" (spec 9.1, `mailbox-record`).
- Not proven: no live head has exercised mail without the bind (`p-44ykzsqy3b` is the open live mail suite row), so
  removal needs that live proof first.

## Live rows for fg-server2 (confined supervisor head and secretary head, activated release built from this tree)

1. `node test/live/head-grant-probe.live.mjs --dry-run`, then as is; record the JSON table.
2. In each head: `echo "$CARGO_TARGET_DIR"` (expect `<project>-worktrees/targets/head-<role>`), `touch "$CARGO_TARGET_DIR/x"` (ok),
   `touch .fgos/z` (read-only error as designed), then `cargo test -p fgos-execution-engine --test confinement_policy --locked`
   and `npm test -- test/scripts/check-decision-citation-drift.test.mjs` (before: EROFS rows 3 and 4 of the diagnosis).
3. `fgos friction record ...` then `fgos friction list`; `fgos mailbox send --to head:supervisor-<name> "cage probe"`;
   `fgos questions answer <unknown-id>` (expect `question-unknown`).
4. Rotate the head and confirm the second attempt reuses the directory (warm: `cargo test` no longer rebuilds from cold).
5. `fgos worktree targets` lists `head-<role>`; `fgos worktree targets --reap` only while no head runs.
6. Optional RUL104 check: with the `mailbox-record` bind removed on a throwaway build, send and receive mail from a confined head.
