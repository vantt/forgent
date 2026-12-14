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
