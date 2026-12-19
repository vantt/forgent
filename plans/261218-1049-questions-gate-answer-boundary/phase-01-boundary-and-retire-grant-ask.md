# Phase 1: State the boundary and retire gate grant --ask

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md`: Outcome (the boundary sentence, verbatim), Facts, Choices, criteria 1 to 8.
- `docs/platform/questions/spec.md` sections 1, 4, 5 and 9; `docs/platform/human-gate/spec.md` sections 1, 4, 7, 8
  and 10.
- `packages/human-gate/rust/src/ops.rs`: `GrantTarget`, `Door::grant`, the merge-consent refusal text.
- `apps/fgos/src/wiring/human_gate.rs`: the `grant` sub-command, the `ask` output text, `grant_subject`.
- `apps/fgos/tests/human_gate_verb.rs` (the `grant` scene) and `packages/human-gate/rust/tests/require.rs` (the tests
  calling `GrantTarget::Ask`).
- `packages/host-runtime/contracts/command-routes.json` (`gate.grant` flags) and `command-manifest.json` (the `grant`
  entry).

## Files it may write

`docs/platform/questions/spec.md`, `docs/platform/human-gate/spec.md`, `docs/how-to/measure-a-real-case.md`,
`packages/component-authority/model/components.yaml`, `packages/human-gate/rust/src/ops.rs`,
`packages/human-gate/rust/tests/require.rs`, `packages/human-gate/rust/tests/cross_store.rs`,
`test/rust-host/fixtures/store-declaration-vectors.json`, `packages/human-gate/contracts/refusals.v1.json`,
`apps/fgos/src/wiring/human_gate.rs`, `apps/fgos/tests/human_gate_verb.rs`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`core/skills/fgos-routing/SKILL.md`, `domains/coding/skills/fgos-coding-exploring/references/gate-mechanics.md`,
`domains/coding/skills/fgos-coding-validating/references/gate-auto-approve-mechanics.md`,
`changelog.d/261218-1049-gate-grant-subject-only.md` (new). The files of `verify.regenerate.files` are rebuilt by
step 7, never by hand.

## Steps

1. Run impact analysis on `Door::grant` and `GrantTarget` (GitNexus `impact`, upstream); if it names a caller the
   plan's Facts do not, stop and report it to the lead.
2. Code: drop `GrantTarget` and make `Door::grant` take the subject (and the optional option) only; keep the
   `agent-channel-cannot-grant` check and the pending-ask lookup. Remove `--ask` and `--source` from the `grant`
   sub-command, its route flags and its manifest entry (description and examples). Delete `ask-unknown` and
   `source-not-allowed` from `refusals.v1.json` and every use.
3. Change the two texts that named `gate grant --ask` (the `gate ask` output in `human_gate.rs`, the merge-consent
   refusal in `ops.rs`) to print `fgos questions answer <q-id> --option "<approving label>"` with the ask's real
   approving option.
4. Tests: in `human_gate_verb.rs`, move the owner case of the grant scene to `questions answer <id> --option
   <approving label>` and keep the agent case refused `answer-not-owner`; retire the `--source` case (the behaviour is
   removed). In `require.rs`, move the channel and refusal cases that used `GrantTarget::Ask` to answer through the
   test asker directly (the channel rule they prove stays) and retire the `ask-unknown` case (removed). In `cross_store.rs`, the owner on B grants the synced ask through the subject
   form. In `store-declaration-vectors.json`, the `gate grant` vector becomes `grant --subject -`. Name in the
   commit which test now owns each moved case.
5. Docs: add to section 1 of both specs the boundary sentence from `plan.md` Outcome, word for word, and below it one
   table between the lines `<!-- answer-boundary:table -->` and `<!-- /answer-boundary:table -->`, identical in both
   files, with columns `Act | Owner uses | Agent uses`: ask a question (`fgos questions ask`; agent the same), answer
   any question, a gate's ask included (`fgos questions answer`, dashboard, Claude prompt; agent: refused, a secretary
   or shaper relay never grants), approve a gate subject with no ask yet (`fgos gate grant --subject`; agent: refused),
   decide whether a step needs a human (agent: `fgos gate check`), ask for a gate (agent: `fgos gate ask`), approve a
   Workflow gate step (`fgos workflow answer --approve`), ack and cancel (`fgos questions ack|cancel`; asker or
   supervisor/secretary). Update human-gate sections 4 (grant row), 7 (CLI row), 10 (refusals) and questions
   sections 4 and 9 (Human gate row) to match; add one dated entry to each spec's decision-history section citing
   p-pdnsgsjkl7. Update `docs/how-to/measure-a-real-case.md` and the routing skill and two skill references to name
   `fgos questions answer`.
6. Model: in `components.yaml`, add to `questions.owns` "every answer to a question, a gate's ask included" and to
   `questions.mustNotOwn` "whether an answer grants a gate"; add to `human-gate.owns` "whether a recorded answer grants
   a gate; granting a subject with no ask" and to `human-gate.mustNotOwn` "recording an answer". Write the changelog
   fragment (`- Removed:` bullet naming the replacement command).
7. Run `verify.regenerate.run` from `.fgos/config.yaml`, then commit.

## Verify

```bash
cargo test -p fgos-human-gate
cargo test -p fgos --test human_gate_verb
node scripts/run-tests.mjs test/git/e2e-consumer-noncoding.test.mjs
fgos coding authority check
rg -n "GrantTarget|source-not-allowed|ask-unknown" apps packages
rg -n "gate grant --ask" apps packages core domains docs/how-to
diff <(sed -n '/answer-boundary:table -->/,/\/answer-boundary:table/p' docs/platform/questions/spec.md) \
     <(sed -n '/answer-boundary:table -->/,/\/answer-boundary:table/p' docs/platform/human-gate/spec.md)
fgos coding test run --base <branch point>
```

Pass condition: every command succeeds, both `rg` print nothing and the `diff` is empty.

## Rollback

Revert the phase commit; no event shape changes.
