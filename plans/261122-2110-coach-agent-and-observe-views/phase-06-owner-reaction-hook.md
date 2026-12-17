# Phase 6: Owner-reaction hook, one producer

Capability: `code:implement`. Wave 3. Depends on phase 3 (`--private-detail`). Uses the `owner-communication` friction
layer and the reaction-signal table of `core/skills/_shared/owner-communication.md` (both delivered by
`261122-1950-owner-communication-standard`). Serves the settled decisions "one generic loop" (the owner's reactions
are one producer among many, with no special store, view or coach logic) and "private text never in git".

This is the dropped phase `plans/261122-1751-owner-communication-standard/phase-02-capture-owner-reaction.md`
(commit `c61de4c1c`), reused with these changes: the owner's words and the previous agent message go to the private
store; the hook is an ordinary friction producer; the hook rows come from the Rust hook table and reach a project
through `fgos doctor --fix` (`fgos setup` is retired); this repository's `.claude/settings.json` stays outside the
footprint.

## Inputs

- `git show c61de4c1c:plans/261122-1751-owner-communication-standard/phase-02-capture-owner-reaction.md` (the signal
  list T1, T3, T4, T5, T6, T8, T9 and their phrases).
- `core/skills/_shared/owner-communication.md`, section "Reaction signals (provisional)".
- `apps/fgos/src/wiring/decision_question_hook.rs` and `apps/fgos/tests/decision_question_hook.rs`, and commit
  `febe22b011` (the model for a native hook kind: `routing.rs` `HookKind` and `ALL`, `main.rs` dispatch,
  `wiring/mod.rs`, `tests/all.rs`, bounded stdin, transcript tail, fail-open on every path).
- `apps/fgos/src/wiring/questions_hook.rs` (the existing UserPromptSubmit receipt hook; it stays as it is).
- `apps/fgos/src/routing.rs` `window_call` (inside a confined head, `fgos friction record` goes through the request
  socket because the sandbox keeps `.fgos/observe` read-only; the secretary, the owner's own session, is confined).
- `packages/distribution/rust/src/agent_hooks.rs` (the one hook table, `claude_questions("--event
  user-prompt-submit", "UserPromptSubmit")`), `packages/distribution/contracts/agent-hooks.v1.json`,
  `packages/distribution/contracts/doctor-registry.v1.json` (the `.claude/settings.json` hooks row),
  `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, `apps/fgctl/tests/goldens/`.
- `docs/platform/packaging-distribution/spec.md` (the hook table's documentation).

## Files it may write (footprint)

`packages/observe/contracts/owner-signals.v1.json` (new), `apps/fgos/src/wiring/owner_reaction_hook.rs` (new),
`apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/src/main.rs`, `apps/fgos/tests/all.rs`,
`apps/fgos/tests/owner_reaction_hook.rs` (new), `packages/host-runtime/contracts/command-manifest.json`,
`packages/host-runtime/contracts/command-routes.json`, `packages/distribution/contracts/agent-hooks.v1.json`,
`packages/distribution/contracts/doctor-registry.v1.json`, `packages/distribution/rust/src/agent_hooks.rs`,
`packages/distribution/rust/tests/goldens/**`, `apps/fgctl/tests/goldens/**`,
`docs/platform/packaging-distribution/spec.md` (its hook table only).

## Steps

1. `packages/observe/contracts/owner-signals.v1.json`: one entry per text-detectable signal (T1, T3, T4, T5, T6, T8,
   T9) with a stable signature and its phrase list, matched case-insensitively; marked provisional and refined by the
   coach. T2, T7, T10, T11 and T12 stay with the agents' own recording.
2. `HookKind::OwnerReaction` (`owner-reaction`) in `routing.rs`, in `ALL` and its route test; dispatch in `main.rs` to
   `wiring::owner_reaction_hook::main`; register the hook subcommand where `decision-question` is registered.
3. `owner_reaction_hook.rs`: `fgos hook owner-reaction --event user-prompt-submit` (Claude Code only). Read the prompt
   through the Claude adapter and match the signals. For each matched signature record one friction with kind
   `awkward`, layer `owner-communication`, class the signature, subject the session, producer `owner-reaction-hook`,
   `--private-detail` holding the owner's words and the last assistant message (from the transcript tail). Record
   through the same door `fgos friction record` uses, so inside a confined head it travels the request socket; never
   a direct write that works only unconfined. Never print, never block, catch panics, exit 0 on every path.
4. The hook row beside the questions UserPromptSubmit row in `agent_hooks.rs` and `agent-hooks.v1.json`, guarded
   `|| true` with a 10 s timeout; the replay vectors and the fgctl uninstall goldens; the doctor registry's hooks row
   text (its `fgos doctor --fix` installs the row in a project).
5. Tests in their owning files. `apps/fgos/tests/owner_reaction_hook.rs` (registered in `tests/all.rs`): "khoan, cái
   này là gì" records exactly one friction with layer `owner-communication`; no file under `.fgos/observe/records/`
   contains "khoan" or "là gì" and the private store does; a neutral prompt records none; an unwritable store still
   exits 0 with empty stdout. Extend the distribution vectors for the new row.
6. Document the row in the hook table of `docs/platform/packaging-distribution/spec.md`.

## Verify

```bash
cargo test -p fgos --test all owner_reaction_hook
cargo test -p fgos routing
cargo test -p fgos-distribution
node --test test/scripts/rust-test-targets.test.mjs
```

Pass: every command exits 0.

## Rollback

`git revert` of this phase's commit removes the hook kind, its row and its signal file. Projects that already ran
`fgos doctor --fix` keep a row guarded by `|| true`, which then records nothing, until their next fix.
