# Phase 9: fourth review (fifth unit brief)

The review of the fourth unit (`bf68073c6f..9c18ae4a24`) confirmed items 1, 2 and 4-8 of `phase-09-review-fixes-3.md`
correct, and every run green (`fgos-git` land 41, `fgos-supervision` land 163, `session_write_publish` 30,
`backlog_door` 17, `backlog_add` 20, fmt clean). Keep all of that. Item 3 is wrong, and the fault is the brief's: it
asked for "the commit writer, never the landing process", but a git commit carries no writer of its own, and the land's
`writer` (`apps/fgos/src/wiring/supervision.rs` ~699, `resolve_current().id`) is the landing process's identity. The
fourth unit then built a second agent-vs-person rule (`listed_is_agent`, `cli: "shell"` = person, and
`agent_in_ancestry` walking up from the terminal-head PID, which sits above the agent CLI), so an env-less agent (agy,
or a scrubbed env) can be classified as a person and import a person-only transition. The lead corrects the brief as
below (decided inside the plan's frame, design principle 7: one authority). In a "Fifth unit" section of
`reports/phase-09-land-render-and-reverse-load.md`, say what you did per item and name its proof.

## Blocking

1. **One identity door for the checkpoint's caller.** Resolve the caller once per land through the identity door the
   other `fgos backlog` writes use (`portfolio::resolve_caller` / the `Caller` resolution in
   `apps/fgos/src/wiring/portfolio.rs` ~2290-2305, which checks `agent_in_ancestry` from the process's own PID
   upward). Delete `listed_is_agent`, the `os_process_tree` / PID-writer branch and the directory scan in
   `checkpoint_caller`; no second rule decides agent vs person. Fail closed: when the caller cannot be resolved, or
   the process table cannot be read, the caller is an agent (person-only transitions refused), never a person.
2. **Carry the resolved caller, do not re-resolve (S1, N4).** Pass the resolved caller (handle, roles, machine,
   `is_agent`) into `CheckpointRequest` and `Settlement` (or the deferred records) instead of a writer string, so load
   and settle use the same caller and a person-only status set accepted at load cannot be refused at settle after the
   push. `writer_is_dead` and other uses of the writer string stay as they are.
3. **Proofs on the real path.** Rewrite `reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent`
   to inject a resolved caller through the same seam production uses (person caller imports `paused -> todo`; agent
   caller is refused), and add one proof that an unresolvable caller is treated as an agent. Retire any test that
   only proved the directory lookup by handle, naming the test that now owns the behaviour (design principle 8).
   The earlier rule "attribute to `CheckpointRequest.writer`, never `resolve_caller()`" is withdrawn: the test that
   failed inside an agent session must inject its caller, not read the process environment.

## Nits

4. `packages/supervision/rust/src/land.rs` ~4024: a non-UTF-8 tree path is refused, not dropped; ~4042: `self.object`
   returning `Ok(None)` for an OID the tree just listed refuses (corruption), not "absent".
5. `apps/fgos/tests/session_write_publish.rs` ~3275: remove the stray thinking-aloud comment.
6. The secretary test (~595) reuses `run_in_child` (~2044) instead of an inline copy.

Run `cargo test -p fgos-supervision --test land` (slow, ~4 min; let it finish), `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1
cargo test -p fgos --test session_write_publish --test backlog_door --test backlog_add`, and `cargo fmt --all --
--check`, and report counts.
