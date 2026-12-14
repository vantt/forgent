# Phase 10: Skills ask through the door; `gate-approve` is removed

The coding skills stop self-enforcing gates in prose and the last writer of the self-declared approval record goes.
Runs beside phases 11 and 12 (disjoint files).

## Inputs (read first)

- Skill gate prose: `domains/coding/skills/fgos-coding-exploring/SKILL.md`, `references/gate-mechanics.md`,
  `references/lock-decisions-and-write-context.md`, `references/re-entry-from-planning.md`;
  `domains/coding/skills/fgos-coding-validating/SKILL.md`, `references/gate-auto-approve-mechanics.md`;
  `domains/coding/skills/fgos-coding-planning/references/approach-and-shape.md`, `references/verify-sync-and-gap.md`;
  `domains/coding/skills/fgos-coding-discovering/SKILL.md`; task specs `domains/coding/task-specs/lock-decisions.md`,
  `validate-plan.md`, `answer-question.md`, `judge-ambiguity.md`; workflows `domains/coding/workflows/bugfix.yaml` and
  `feature.yaml` (the `plan-validated` milestone's evidence text); `core/skills/fgos-routing/SKILL.md` (the gate
  contract paragraph). Find every line with `rg -n "gate-check|gate check|gate-approve|contextApprove|validateApprove|gate-bypass" core domains`.
- `gate-approve` end to end: `bin/fgos.mjs` `case 'gate-approve'` and the `recordGateApprove` import;
  `src/state/store.mjs` (`GATE_APPROVE_GATES`, `GATE_APPROVE_ACTORS`, `recordGateApprove` and its doc comment; the
  `work.gate-approve` entry of the staging list near the `fgos decision` comment); `src/state/replay.mjs`
  (`case 'work.gate-approve'` fold); `src/cli/command-registry.mjs` entry `gate-approve`.
- `fgos gate ask` output (phase 4) and the hook marker rule (phase 5).

## Footprint

Modify: the skill, task-spec and workflow files above, `core/skills/fgos-routing/SKILL.md`, their renders under
`.agents/skills/` and `plugins/fgOS/skills/` (`npm run build:skills` only), `bin/fgos.mjs`, `src/state/store.mjs`,
`src/state/replay.mjs`, `src/cli/command-registry.mjs`, the regenerated `command-routes.json` and
`command-manifest.json`, `test/cli/command-registry.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`,
`test/cli/fgos-decision-kind.test.mjs`, `test/rust-host/command-routes.test.mjs`,
`test/event-store/staging-returns.test.mjs`, `test/state/store.test.mjs`, `test/state/runtime-coordination.test.mjs`.
Delete: `test/cli/fgos-gate-approve.test.mjs`.

## Requirements

1. **Skill flow (both gates).** `fgos gate check` decides. `auto`: continue and print the one visible line (gate-bypass
   D3 kept); the door recorded `human-gate.auto`, so the separate `fgos decision "auto-approved ..."` step goes. `ask`:
   `fgos gate ask` with the decision-question text, then, on Claude Code, `AskUserQuestion` with the question text
   and option labels exactly as `gate ask` printed them (the `[q-<id>]` marker included); on Codex and agy a pointer
   to the dashboard and a human terminal. A plain-chat answer is not a grant: re-ask through a channel. The verify
   command is set with `fgos edit <id> --verify` before the advance. The guarded verb refuses when no grant exists, so
   the prose no longer asks the agent to obey anything.
2. **Routing contract** (`fgos-routing`): one paragraph naming the three channels and the refusal names; the "agent
   must obey the result" prose goes.
3. **Delete `gate-approve`** end to end (verb, store function and its sets, registry entry and the `actor` text,
   route). The replay fold of old `work.gate-approve` events goes; replay's unknown-type branch ignores them (confirm
   in `src/state/replay.mjs` and with one case in `test/state/store.test.mjs`). The type stays registered in
   `packages/work-state/contracts/event-streams.v1.json` so history stays readable by the Event Store.
4. Regenerate renders and routes.

## Steps

1. Skill and task-spec prose; routing contract; workflow milestone text; `npm run build:skills`.
2. Delete `gate-approve` (verb, store, fold, registry, route) and its tests; regenerate routes.
3. `rg` sweep; fix every stale mention outside `docs/` (phase 12 owns `docs/`).

## Tests

| Retired | Now owned by |
|---|---|
| `test/cli/fgos-gate-approve.test.mjs` (whole file) | behaviour removed; approval recording is owned by `packages/human-gate/rust/tests/require.rs` and `apps/fgos/tests/human_gate_verb.rs` |
| `gate-approve` rows in `test/cli/command-registry.test.mjs`, `test/rust-host/command-routes.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`, `test/cli/fgos-decision-kind.test.mjs`, `test/event-store/staging-returns.test.mjs`, `test/state/runtime-coordination.test.mjs` | the same files, rows removed; no new case |
| `recordGateApprove` fixture uses in `test/state/store.test.mjs` | one case kept, rewritten: an old `work.gate-approve` event replays without error and changes no field |

## Verify

```bash
npm run build:skills && git status --short .agents plugins
node scripts/export-command-selectors.mjs --check
node scripts/run-tests.mjs test/cli/command-registry.test.mjs test/rust-host/command-routes.test.mjs test/cli/subcommand-flag-drift.test.mjs test/cli/fgos-decision-kind.test.mjs test/event-store/staging-returns.test.mjs test/state/store.test.mjs test/state/runtime-coordination.test.mjs test/setup/skill-wrappers.test.mjs test/intake/plan.test.mjs
rg -n "gate-approve|recordGateApprove|canAutoApprove\b|gate-check" src bin core domains packages apps -g '!**/history/**'
```

Pass: generated files change only with their sources; tests green; the `rg` prints only the Work stream contract's
type entry and the observe reader (phase 11 removes the latter).

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| A running agent on an older skill render calls the removed `gate-approve` | M x L | The unknown-verb error lists `gate`; installed releases carry their own renders, so only a mixed install meets it |
| Skill text and verb output drift (marker, labels) | L x M | The skill quotes `gate ask`'s output instead of restating it; the hook test (phase 5) pins the marker |

## Rollback

`git revert` of the phase commit; the previous skills and verb return together.
