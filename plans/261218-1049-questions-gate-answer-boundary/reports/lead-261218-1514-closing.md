# Closing report: questions-gate-answer-boundary (phase 1)

Branch `plan/qgab`, rebased on `origin/main` `fd373a925c`. Plan and phase stay `status: draft`; the main session lands.

## What changed

- Refresh (`plan:` commit): two uses of the ask form the plan missed joined the footprint and Facts:
  `packages/human-gate/rust/tests/cross_store.rs` (`GrantTarget::Ask`) and
  `test/rust-host/fixtures/store-declaration-vectors.json` (`gate grant --ask q-1`). No owner decision needed.
- `Door::grant(subject, option)` replaces `grant(GrantTarget, option, source)`; `GrantTarget`, `ask-unknown` and
  `source-not-allowed` are gone. The `Asker::answer_as_owner` port lost its `source` parameter: after the change both
  callers passed none.
- `fgos gate grant` takes only `--subject` and `--option` (route, manifest, wiring). `gate ask` and
  `merge-consent-missing` print `fgos questions answer <q-id> --option "<approving label>"`.
- Both specs carry the boundary sentence and the same verb table in section 1, between the
  `answer-boundary:table` markers; human-gate sections 4, 7 and 10 and questions sections 4 and 9 were updated, and
  each spec has one dated history entry citing p-pdnsgsjkl7. The `questions` and `human-gate` model rows state the
  boundary from each side; the rendered tables were regenerated.
- The routing skill, the two gate skill references and `docs/how-to/measure-a-real-case.md` name
  `fgos questions answer`. Changelog: `changelog.d/261218-1049-gate-grant-subject-only.md`.

## Test ownership

| Behaviour | Owning proof |
|---|---|
| The owner approves a gate ask through `questions answer`; an agent is refused `answer-not-owner`; `ask` prints the command | `apps/fgos/tests/human_gate_verb.rs`, grant scene (moved from `gate grant --ask`) |
| The `merge-consent-missing` text names the command with the approving label | `require.rs`, merge_consent test (failed first, then passed) |
| Human channels grant (terminal, dashboard, Claude hook) | `require.rs` `a_human_answer_grants_...`, which now answers through the test asker |
| An agent caller and the MCP channel are refused | `require.rs` `an_agent_channel_or_an_agent_caller_cannot_grant`, which uses the subject form |
| A grant crosses machines | `cross_store.rs`, which uses the subject form |
| Retired | the `ask-unknown` case and the `source-not-allowed` verb case: their behaviour was removed |

## Gates

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | ok |
| `cargo clippy -p fgos-human-gate -p fgos --all-targets -- -D warnings` | ok (3 warnings come from vendored `arraydeque`, not from a touched crate) |
| `cargo test -p fgos-human-gate` | ok (33 + 2) |
| `cargo test -p fgos --test all human_gate_verb` (criterion 4) | ok |
| `cargo test -p fgos` (bin and every test target) | 4 reds under load, each passes when run alone (see below) |
| `node scripts/run-tests.mjs test/git/e2e-consumer-noncoding.test.mjs` (criterion 5) | ok (2/2) |
| `test/cli/fgos-manifest.test.mjs`, store-declaration vector test | ok |
| `fgos coding test run --base origin/main --only node` | 964/967 pass; the 2 reds are below |
| criterion 3 `rg` checks | print nothing |
| criterion 1 table `diff` | empty |
| `fgos coding authority check --diff origin/main` | ok, 0 violations, no new exceptions |
| `fgos coding authority render --check` | ok |
| `fgos coding plan check` | ok |
| census scan | 0 undeclared |
| `npm run build:skills` second run | no drift |
| `node scripts/check-decision-citation-drift.mjs` | no new findings |
| `fgos release check --worktree` (criterion 7) | not run: the verb answers only inside a lead head session; it is the lead's host step |

## Reds and their cause

- Passed when run alone, so they come from machine load: `mailbox_body` (bin), `mailbox_routes::need_ack_...`
  (`all`), `backlog_add::two_adds_...` and `supervision_verbs::a_full_tick_...`.
- `test/scripts/check-decision-citation-drift.test.mjs` (the real-root CLI case) is red on `origin/main`. Two backlog
  rows that landed on trunk today, `p-ein2j3mkf7` and `p-fitrhijwu5`, cite `RUL104` and `ADR0086` with no gloss. This
  change does not touch them.
- `test/event-store/door-fixtures.test.mjs`: the E3 census bench hit its 45 s `spawnSync` timeout, in the batch and
  alone. It runs `scripts/git/e3-bench.mjs`, which this change does not touch. The likely cause is machine load. It
  was not rerun on `origin/main`.

## Follow-ups

- The lead or the main session runs `fgos release check --worktree <path>` before land. The branch touches
  `packages/human-gate/**` and `packages/*/contracts/**`, so the land asks for merge consent.
- Overlap with `261218-1217-iron-law-refusal-from-facts`: this branch edits only the `ask` and `grant` arms and
  `grant_subject` in `human_gate.rs`, the `gate.grant` route flags and manifest entry, the grant scene of
  `human_gate_verb.rs`, and human-gate spec sections 1, 4, 7 and 10 plus a history entry. It does not touch
  `land_consent` or the Iron Law text.
