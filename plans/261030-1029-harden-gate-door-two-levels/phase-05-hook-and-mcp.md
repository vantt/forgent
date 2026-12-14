# Phase 5: The Claude `AskUserQuestion` answer hook; MCP cannot approve

Decision 55 (2a): a human answer counts from the hook on the real `AskUserQuestion` result, the dashboard, or a
terminal with no agent ancestor. The dashboard and terminal routes already exist in the questions door; this phase
adds the hook route and closes the MCP route. Runs beside phases 6 and 7 (disjoint files).

## Inputs (read first)

- `docs/platform/questions/spec.md` sections 5 (who may answer, `--source`, the secretary and shaper exceptions) and
  8 (the receipt hook); `packages/questions/rust/src/usecase.rs` `answer`, `resolve_option`.
- `apps/fgos/src/wiring/questions_hook.rs` (argument parser `--event`, `is_ours`, `caller_of`) and
  `apps/fgos/tests/questions_hook.rs`.
- The hook table: `packages/distribution/rust/src/agent_hooks.rs` `hook_rows()` (the `claude_questions` builder),
  `packages/distribution/contracts/agent-hooks.v1.json` (`rowsMailboxOn.claude`),
  `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, `test/setup/agent-hooks.test.mjs`,
  `apps/fgctl/tests/goldens/uninstall-answer-*.json`, `packages/distribution/contracts/doctor-registry.v1.json`
  (the Claude hooks row description). The precedent commit is `203d4746ae` (same file set).
- The measured payload shape. Claude Code transcripts record the tool result of `AskUserQuestion` as
  `toolUseResult = { questions: [{question, header, options[{label, description}], multiSelect}], answers:
  { "<question text>": "<selected label or typed text>" }, annotations }`; the PostToolUse hook receives the same
  object as `tool_response` beside `session_id`, `tool_name`, `tool_input`.
- `apps/fgos-gateway/src/mcp.rs` (`answer_work` with its third `approve` argument, `approve_work`, `call_verb`) and
  its tests (`execute_answer_work_forwards_approve_when_passed_as_third_argument`).

## Footprint

Modify: `packages/questions/rust/src/usecase.rs`, `packages/questions/contracts/refusals.v1.json` (only if a new
refusal code is needed), `apps/fgos/src/wiring/questions_hook.rs`, `apps/fgos/tests/questions_hook.rs` (plus a
fixture under `apps/fgos/tests/fixtures/` holding one redacted payload), `packages/distribution/rust/src/agent_hooks.rs`,
`packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, `packages/distribution/contracts/agent-hooks.v1.json`,
`packages/distribution/contracts/doctor-registry.v1.json`, `apps/fgctl/tests/goldens/uninstall-answer-failed.json`,
`apps/fgctl/tests/goldens/uninstall-answer-plan.json`, `.claude/settings.json` (the re-rendered row only),
`test/setup/agent-hooks.test.mjs`, `src/cli/command-registry.mjs` (the `hook` help line naming the new event) and
the regenerated `command-manifest.json`, `apps/fgos-gateway/src/mcp.rs`, `apps/fgos-gateway/src/gateway.rs`
(`spawn_fgos_verb` only).

## Requirements

1. **Use case** `Questions::answer_from_tool_result(id, selected, session_id)`: the question is open, its asker's
   `sessionId` equals `session_id`, and `selected` resolves to one of its options (`resolve_option`); then it appends
   `questions.answered` with `by` the owner and `via` `hook:claude`. Otherwise it writes nothing and returns the
   reason (`not-asker`, `question-not-open`, `question-unclear`). The caller-ancestry rule does not apply on this
   route: it is the AskUserQuestion result the host recorded, the same exemption shape as the secretary's, and the
   same-user limit (Q3 (a)) is stated in the spec.
2. **Hook event** `fgos hook questions --event post-tool-use`: parses the payload with the existing mailbox adapter
   (`fgos_mailbox::hook::Adapter::Claude.parse(HookEvent::PostToolUse, ..)`, which already yields `session` and
   `subordinate`; `packages/mailbox/rust/store/src/hook/mod.rs` is not changed), reads `tool_name` and
   `tool_response` from the same JSON, writes nothing for a subordinate (subagent) event or when the payload's
   session is not the caller's (`IdentityCaller`), and then: ignores any tool but `AskUserQuestion`; for each `answers` entry whose question text holds a `[q-<id>]` marker, calls the use case with
   that id, the selected text and the payload's session (resolved the way the receipt hook resolves it). Free text
   that is no option, a missing marker or an unknown shape is a quiet no-op. It never blocks the tool call, exits 0,
   and prints one line of additional context per answer recorded ("q-... answered: <label>").
3. **Hook row**: one Claude row, kind `questions`, event `PostToolUse`, matcher `AskUserQuestion`, args
   `--event post-tool-use`, built by the existing `claude_questions` builder; vectors, contract rows, fgctl
   uninstall goldens and the doctor description updated; `.claude/settings.json` re-rendered from the table the way
   `203d4746ae` did. Codex, agy, omp and pi get no row (no result hook that reaches the session); their users answer
   on the dashboard or a terminal.
4. **MCP**: `answer_work(id, text)` loses its approve argument (an MCP answer is a clarification only; its
   description says approvals go through the dashboard or a human terminal). Every verb run for MCP
   carries `FGOS_CALLER_CHANNEL=mcp` in its environment; REST routes (the dashboard) do not. The `VerbGateway` port
   (`ports.rs`) is unchanged: `spawn_fgos_verb` takes an optional extra environment, and `build_mcp_service` wraps
   the gateway it is given in a small adapter that passes the marker (MCP and REST share one process and one
   token, so the marker is the only thing that tells them apart; verified `gateway.rs` `build_router_with_cap` nests
   `/mcp` on the same router).
   The door refuses a grant on that channel (phase 3 `channel.rs`), so `approve_work` with no grant is refused
   `merge-consent-missing` once phase 9 lands.
5. `fgos gate ask` (phase 4) already prints the marker and the option labels to copy into `AskUserQuestion`; check
   its text names `[q-<id>]` exactly as this parser reads it.

## Steps

1. Build the fixture from the measured shape (one question with a `[q-test]` marker, two options, the selected
   label), redacted of any real text.
2. Use case and its tests in `packages/questions` (the exemption applies only on this entry; `answer` is unchanged).
3. Hook event parsing and `apps/fgos/tests/questions_hook.rs` cases.
4. Hook row through the table; regenerate vectors and goldens with their owning tests' update path; re-render
   `.claude/settings.json`.
5. MCP change and its tests.

## Tests

| Retired | Now owned by |
|---|---|
| `mcp.rs` `execute_answer_work_forwards_approve_when_passed_as_third_argument` | behaviour removed; rewritten in place as "answer_work never forwards an approval and marks its child as the MCP channel" |
| none else | the hook table's existing table-driven tests gain the row (vectors, `test/setup/agent-hooks.test.mjs`), no new file |

New owning proofs: `apps/fgos/tests/questions_hook.rs` "an AskUserQuestion result answers the asking session's own
question once" and "a result for another session's question writes nothing"; `packages/questions` use-case test
"the tool-result route records via hook:claude and refuses a non-asker".

## Verify

```bash
cargo test -p fgos-questions
cargo test -p fgos --test questions_hook
cargo test -p fgos-distribution
cargo test -p fgctl
cargo test -p fgos-gateway
cargo clippy -p fgos-questions -p fgos -p fgos-distribution -p fgos-gateway -- -D warnings
node scripts/export-command-selectors.mjs --check
node scripts/run-tests.mjs test/setup/agent-hooks.test.mjs test/cli/command-registry.test.mjs
```

Pass: green. Live check (acceptance 9) is fg-server2's after activation.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| Claude Code changes the PostToolUse payload | M x M | Quiet no-op on an unknown shape; the question stays open on the dashboard; one friction row names the shape |
| An agent forges a payload (same-user limit) | L x H | Only the asking session's own open question, only an existing option; `via` and writer recorded; Q3 (a) |
| The previous release's `fgos setup` meets the new row | L x L | Table-driven install migrates only its own rows; the shim answers an unknown event with exit 0 under `|| true` |

## Rollback

`git revert` of the phase commit; the next `fgos setup` of the previous release removes the row it does not know
only if its table owns it, else the owner guide names the one `.claude/settings.json` line.

## Deviations (implementation, 2026-12-14)

- **MCP marker through the port, not a wrapping adapter.** `build_mcp_service` receives `Arc<dyn VerbGateway>`, and
  an adapter around a trait object cannot add an environment to the child the inner gateway spawns. The port gains
  one method with a default, `VerbGateway::run_verb_for_channel(args, channel)` (test doubles keep the default; the
  one real adapter `FgosCliGateway` passes the channel to `spawn_fgos_verb(root, args, channel)`, which sets
  `FGOS_CALLER_CHANNEL`). MCP's single chokepoint `call_verb` calls it with `fgos_human_gate::channel::MCP`, so every
  bound function is marked. The constants come from the door crate (`apps/fgos-gateway/Cargo.toml` gains
  `fgos-human-gate`; `apps/fgos-gateway/Cargo.lock` regenerated: both outside the listed footprint).
- **Session check.** The payload's `session_id` must equal this hook process's writer id
  (`fgos_identity::resolve::resolve_current()`), the rule the mailbox drain applies; the use case then compares the
  question's asker with the Identity session of the hook process (`IdentityCaller`).
- **Confined heads.** The hook writes the question stream directly. A head confined from the stream (its request
  socket set, stream not writable) gets a quiet no-op, like the receipt hook's read; the owner answers on the
  dashboard or a terminal. No head-socket route was added (RUL104).
- **Fixture** `apps/fgos/tests/fixtures/ask-user-question-post-tool-use.json` (shape measured from a real transcript:
  `toolUseResult = {questions, answers: {<question text>: <label>}, annotations}`).
- `fgos gate ask` now prints the `[q-<id>]` marker and the option labels to copy (requirement 5).
- `test/setup/agent-hooks.test.mjs` needed no change (it asserts no questions row).
