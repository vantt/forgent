# Phase 8: Work doors call `require`; Work drops its approval flag

The two skill gates become enforced at the verbs that perform the step, and the engine's own consent parks release
on a grant instead of on the Work view. The Work `approved` flag and the record-as-authority release go (L10).
Runs beside phase 9 (disjoint files).

## Inputs (read first)

- `plan.md` Data flow; `src/native/human-gate-door.mjs` (phase 4); the `gate` verb's subject and refusal shapes
  (phase 3 file `phase-03-gate-log-and-ops.md`, Requirements 2, 3 and 7).
- `src/intake/discovery.mjs` `resolveDiscovery` (the locked-context skip that advances, the `contextApprove.verify`
  read); `src/intake/plan.mjs` `resolvePlan` (the heavy-risk and blast-radius gates: `heavyRiskAlreadyConfirmed`,
  `citesRealEvidence`, `keywordRiskGate`, `blastRadiusAlreadyConfirmed`, `blastRadiusGate`, `risksGate`, the
  `planApproveVerify` read, `formatProposalAsk`, `HEAVY_RISK`, `DEFAULT_RISK_GATE_REASON`,
  `BLAST_RADIUS_GATE_THRESHOLD`, every `putInAwaiting`), and where `resolvePlan` takes the Work state lock.
- `src/state/store.mjs` (`moveWorkOnce` writes `approved` on `work.move`; `answerAwaiting`), `src/state/replay.mjs`
  (the `approved` fold of `work.move`), `bin/fgos.mjs` `case 'answer'` and `case 'move'` (both read `--approve`),
  `src/verbs/state/read.mjs` (`fgos show`, `fgos list`).
- `apps/fgos/src/wiring/questions.rs` (how `fgos questions` merges the doctor bridge's Work `asks` beside the store)
  and `src/setup/doctor-bridge.mjs` `readWorkQuestions`.
- `test/helpers/owner-and-agent-callers.mjs` (phase 6).

## Footprint

Modify: `src/intake/discovery.mjs`, `src/intake/plan.mjs`, `src/state/store.mjs`, `src/state/replay.mjs`,
`bin/fgos.mjs` (`answer`, `move`), `src/verbs/state/read.mjs`, `src/cli/command-registry.mjs` (the `--approve`
flag text of `answer`; `move` loses the flag) and the regenerated `command-manifest.json`,
`apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/questions_verb.rs`, tests under `test/intake/`, `test/state/`,
`test/cli/fgos-move.test.mjs`, `test/cli/fgos-intake-4.test.mjs`, `test/cli/fgos-return.test.mjs`.

## Requirements

1. **Context gate at the advance.** The locked-context advance of `resolveDiscovery` calls `gateRequire({kind:
   'context', ref: 'work:<id>', facts: {writes: <item footprint>, capabilities: <item capabilities>}})` before
   `moveStep`. A refusal stops the advance and returns `{outcome: 'gate-refused', code, askId?}` naming the pending
   question. The verify command is the item's own `verify` when real, else `FALLBACK_VERIFY`; the skill sets it with
   `fgos edit <id> --verify` (phase 10). The `contextApprove.verify` read goes.
2. **Plan gate at materialize.** Before writing any child, `resolvePlan` calls `gateDecide` on the plan subject
   (union of the children's footprints and capabilities; `raise` reasons: the blast radius when it reaches
   `BLAST_RADIUS_GATE_THRESHOLD`, and the verdict's own reason when it is `need-human`). `auto`: go on. Else
   `gateRequire`: a covering grant lets it go on; otherwise `gateAsk` once (the formatted proposal as the question,
   `approveOption` the "approve this split" label; `ask-pending` means it was already asked) and then `putInAwaiting`
   with an ask text that names the `q-` id (display and frontier), and return `need-human` as today. One question per
   plan: the skill's validate gate and this park are the same subject (kind `plan`, `work:<id>`), so a grant from
   either covers both. Every door call happens before the Work state lock is taken.
3. **Delete the record-as-authority paths:** `heavyRiskAlreadyConfirmed`, `blastRadiusAlreadyConfirmed`,
   `keywordRiskGate`, `citesRealEvidence` (keep `extractLockedDecisionIds` only if `normalizeChild` still uses it),
   `HEAVY_RISK`, `DEFAULT_RISK_GATE_REASON` (if nothing else reads it), the `planApprove.verify` read (verify comes
   from `work.verify`), the `contextApprove.verify` read.
4. **Work drops `approved`.** `answerAwaiting`, `moveWorkOnce`, the `answer` and `move` verbs stop carrying it; the
   replay fold of it goes. Old events with `approved: true` stay in history and replay as plain answers.
5. **`fgos answer <id> --approve`** grants the item's pending gate questions first (`gateGrant` for each pending ask
   of `work:<id>`, the questions owner check applies), then moves the item as a plain answer. From an agent session
   it refuses as a whole (`answer-not-owner`) and moves nothing. With no pending gate question `--approve` answers as a
   clarification and says so in the envelope (`warnings: ["no-pending-gate"]`), so the dashboard's approve button on a
   non-gate ask keeps working and nobody believes a grant was made. `fgos move --approve` is deleted. The dashboard's Work answer
   (`POST /v1/work/{id}/answer` with `approve`) keeps calling `fgos answer --approve --source gateway:<caller>`
   unchanged; `answer` passes that `--source` to `gateGrant`, so the grant is recorded with `via gateway:*`, and the
   gateway process passes the owner check as it does for S04 today (`packages/questions/rust/src/usecase.rs`
   `answer`, the `gateway:` arm).
6. **One place for the owner.** `fgos questions` (wiring `questions.rs`) drops a Work `ask` whose item has an open
   gate question in the store, so a gate park is listed once, as its question.
7. **Display join.** `fgos show <id>` and `fgos list --json` add `gate: {pending[], granted[]}` from `gateShow({work:
   id})`; nothing decides from it. `list` reads it once for the listed set, not per item.

## Steps

1. Discovery advance onto `require`; verify source.
2. `resolvePlan` onto `decide`/`require`/`ask`; delete the old release and keyword gate.
3. `approved` out of store, replay, `answer`, `move`; `answer --approve` through the door; registry text.
4. Questions-list de-duplication.
5. Display join in `show`/`list`.

## Tests

| Retired | Now owned by |
|---|---|
| `test/intake/plan.test.mjs` heavy-risk park cases (park, release on `--approve` of the same ask, stale answer, D-ID escape, heavy gate before the footprint check) | `packages/human-gate/rust/tests/require.rs` (grant covers, stale grant refused) and `tests/facts.rs` (risk class); `plan.test.mjs` keeps two wiring cases: no grant asks once, parks and writes no child; a grant lets materialize proceed |
| `test/intake/discovery.test.mjs` cases asserting `contextApprove.verify` is used | behaviour removed; one case proves the advance is refused without a grant and passes with one |
| `approved` assertions in `test/state/store.test.mjs`, `test/state/show-list-move-consistency.test.mjs`, `test/cli/fgos-move.test.mjs`, `test/cli/fgos-intake-4.test.mjs`, `test/cli/fgos-return.test.mjs` | behaviour removed (the flag); `fgos-intake-4`'s `answer --approve` case becomes the wiring proof of requirement 5 (owner grants, agent refused, through the phase 6 helpers); the `gate` display field gets one case in the show test |
| `apps/fgos/tests/questions_verb.rs` bridge case | extended in place: a Work ask with an open gate question is listed once |

## Verify

```bash
node scripts/run-tests.mjs test/intake/plan.test.mjs test/intake/discovery.test.mjs test/state/store.test.mjs test/state/show-list-move-consistency.test.mjs test/state/runtime-coordination.test.mjs test/cli/fgos-move.test.mjs test/cli/fgos-intake-4.test.mjs test/cli/fgos-return.test.mjs test/cli/command-registry.test.mjs
cargo test -p fgos --test questions_verb
node scripts/export-command-selectors.mjs --check
rg -n "gates\?\.\[id\]\?\.(approved|contextApprove|planApprove)|keywordRiskGate|citesRealEvidence|approved: true" src bin
```

Pass: green; the `rg` prints nothing.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| A door call spawns under the Work state lock | M x H | Calls placed before the lock; the hot guard refuses loudly; the wiring tests run the real path |
| Items parked under the old release wait for an approval that no longer counts | M x M | They ask once more (`consent-missing`), toward asking; the owner guide lists `fgos list --status awaiting-human` |
| A pre-redesign item relied on `planApprove.verify` | L x L | `work.verify` already carries the real command for post-redesign items; the guide names `fgos edit --verify` |

## Rollback

`git revert` of the phase commit. Old Work events are unchanged; new `work.move` events simply lack `approved`, which
the previous release reads as a clarification (toward asking).

## Deviations (implementation, 2026-12-15)

- **Subject refs carry the gate anchor.** The context subject is `work:<id>#contextApprove` and the plan subject
  `work:<id>#validateApprove` (kind `context` / `plan`), not bare `work:<id>`: `fgos gate check` records its policy
  grant under those refs, and the door matches a subject by kind and exact ref, so only the anchored ref makes "a
  grant from either covers both" true. Facts are `writes` only (the item's footprint, plus each child's at the plan
  gate, as `gate check` builds them); Work items carry no capabilities, so none are sent.
- **No `gateDecide` in `resolvePlan`; `require` then `ask`.** `fgos gate check --gate validateApprove` needs the
  plan file and the session's cost verdict, and anything but `REVERSIBLE` asks; the engine has neither, so a decide
  there could never answer `auto` and would only cost a spawn. The skill's own `gate check` records the policy grant
  (`human-gate.auto`) on the same subject, and `resolvePlan`'s `require` honours it. Without a covering grant the door
  asks once (`ask-pending` reuses the waiting q- id) and the item parks on an ask text naming it; the result carries
  `askId`. A `need-human` verdict always asks (its reason is the question's cause) and parks.
- **Blast-radius raise dropped as dead.** No caller can set `verdict.blastRadius` (`resolveCallerPlanVerdict` never
  copies it; recorded as dead code in `test/intake/plan.test.mjs`'s header since tsk-1x3), so
  `BLAST_RADIUS_GATE_THRESHOLD` and its reason went with the keyword gate rather than becoming a raise nothing feeds.
- **Scope of the plan gate: materialize only.** The gate stands before any child is written (after the
  disputed-verify and footprint-overlap parks, which a better proposal releases). A `pass-through` verdict and the
  tiny/small skip write no child and are not gated here; the risk the old `heavy` keyword guarded on them is now
  judged on the real diff by merge consent (phase 9) and by the skill's `gate check`. Finding for the lead: gating
  pass-through at the engine would need a grant in every runner/e2e path that advances a plan.
- **`fgos answer --approve`** reads the pending asks with `gate show --work <id> --pending` and grants each through
  `gateGrantPendingOf` in `src/native/human-gate-door.mjs` (one small function beside the adapter's others; the
  adapter also exposes the q- id a `consent-missing` / `ask-pending` names as `err.pending`). It answers
  `granted: [q-...]`, or `warnings: ["no-pending-gate"]`. `--source` is passed to the grant as given, so only
  `gateway:<caller>` is taken with a pending gate. `src/verbs/state/move.mjs` (outside the listed footprint) lost its
  `approved` pass-through with `move --approve`.
- **Display join** lives in `src/verbs/state/read.mjs` `gateStateOfWork`: `list` reads `gate show` once for the
  listed set and adds `gate: {pending[{ref, askId}], granted[{ref, source, askId?, at}]}` only to items that have
  gate state; `show` always carries `gate` (empty lists when none). A door that cannot answer (no host, no
  repository) leaves the field out; nothing decides from it.
- **Registry.** Besides `answer --approve` and `move`, the `gate check` description lost its stale "risk keyword"
  wording (phase 7 removed words from `decide`) and names `deny`.
- **Tests.** Retired, behaviour removed or owned elsewhere: `plan.test.mjs` heavy-risk cases (park, release on
  `--approve`, exact-proposal release, stale answer, D-ID escape, heavy before footprint) and the `planApprove.verify`
  preference case, owned by `packages/human-gate/rust/tests/require.rs`, `tests/frame.rs` and `tests/facts.rs`;
  `discovery.test.mjs` `contextApprove.verify` case (removed); `test/direct/fgos-move.test.mjs` `approved` case and
  `test/state/awaiting.test.mjs` `--approve marks the gate approved` (flag removed). Added or rewritten: two plan-gate
  wiring cases in `plan.test.mjs` (no grant asks once, parks, writes no child, a second call reuses the question; a
  grant lets materialize proceed); the discovery skip case now proves refused-without-grant and advance-with-grant;
  `awaiting.test.mjs` proves an old `approved: true` answer replays as a plain answer (requirement 4's history);
  `fgos-intake-4` owns the `answer --approve` wiring (agent refused, owner grants, no-pending warning); one `fgos
  show`/`list` case in `test/cli/fgos-read-3.test.mjs`; `questions_verb.rs` list case extended in place. Decompose
  cases about what a plan writes grant first (`resolveGranted`); the plan and discovery fixtures gain a seed commit
  (the question store names the checkout's commit). `test/helpers/owner-and-agent-callers.mjs` gains `grantAsOwner`
  (which `grantWorkflowGateAsOwner` now uses), `GATE_QUESTION` and `askGate`. Outside the listed footprint, the
  wiring cases that write children through the CLI, the step use case or the runner now grant the split first, and
  run in a committed fixture where they ask: `test/direct/fgos-step.test.mjs`, `test/parity/step-parity.test.mjs`,
  `test/e2e/runner-loop.test.mjs`, `test/e2e/domain-aware-stage-literals.test.mjs`,
  `test/runner/loop/loop-validate-plan-happy.test.mjs`, `test/runner/operation-choice.test.mjs`. A `need-human`
  plan verdict now asks the door, so it needs a checkout with a commit (`ref-invalid` otherwise), as every gate ask
  does.
- **Authority check.** `fgos authority check --diff 74d843425c` adds two findings of this phase, the same shape as
  phases 6 and 7: `src/intake/discovery.mjs` and `src/verbs/state/read.mjs` (use-case) -> `src/native/human-gate-door.mjs`
  (infra). Phase 13 resolves them with the others.
- **Pre-existing red, not this phase:** `test/cli/subcommand-flag-drift.test.mjs` ("the drift scan covers the verbs
  that branch on a positional sub-verb", and "gate (native) ... match the Rust sources") expects no native `gate`
  verb; red since phases 2/4 added it, file unchanged here, in phase 10's footprint.
  `test/git/e2e-consumer-noncoding.test.mjs` ("business-discussion completes in a directory that is not a
  repository") is refused by the door with `event-store-no-repository` at the owner's grant: the non-repo store is
  the Workflow follow-up's work in this worktree, not this phase's (the helper change here sends the same argv).
