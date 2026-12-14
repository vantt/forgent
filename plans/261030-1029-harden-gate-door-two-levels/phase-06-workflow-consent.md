# Phase 6: Workflow consent onto the door

The Workflow `human-consent` guard already has the door's shape (digest-bound, three refusal names). Its approval
today is a flag any caller that is not a dispatched worker can type (`fgos workflow answer --approve`), kept in a
round file the code itself calls agent-written input. After this phase the approval is a door grant. `approved` stays
in the round and the ledger only as the record that a grant was made: it is written only after the door granted,
with the grant's `q-` id beside it, and admission decides from the door. L10: the flag stops being an authority in
the same change; no second consent source remains. Keeping the field leaves the ledger format and every finished
case readable as before (validate-redteam finding F6).

## Inputs (read first)

- `docs/platform/workflow/spec.md` RUL-WF-14 and the `human-consent` guard row; `plan.md` Data flow.
- `src/workflow/case-verbs.mjs` `recordAnswer`, `takeAndRecord` (the advance lock is taken before the round is
  recorded); `src/workflow/case-runtime.mjs` gate-answer rounds (`roundProblem`, `renderAnswerFile`,
  `recordGateAnswerRound`); `src/workflow/case-projection.mjs` `CASE_FOLD['gate.answer']` (unchanged fold, the
  receipt it builds); `src/workflow/case-admission.mjs` `guardMustRows` (`human-consent`);
  `src/workflow/ref-digests.mjs` `stepSubjectDigest`; `src/workflow/runner.mjs` `APPROVAL_REFUSALS` (unchanged).
- `src/native/human-gate-door.mjs` (phase 4).
- `apps/fgos/tests/git_recover_confirm_dead.rs` `recover_as_owner` and `recover_under_agent` (how a test runs a
  real owner caller and a real agent caller without a test seam).
- Tests: `test/workflow/case-admission.test.mjs`, `case-admission-port.test.mjs`,
  `stale-approval-reapproval.test.mjs`, `workflow-runner-cli.test.mjs` (`workflow answer ... --approve`),
  `rg -ln "approved" test/workflow`.

## Footprint

Modify: `src/workflow/case-admission.mjs`, `src/workflow/case-projection.mjs` (the receipt carries the grant id
only), `src/workflow/case-runtime.mjs`, `src/workflow/case-verbs.mjs`, and the tests under `test/workflow/` that
approve a gate. Create: `test/helpers/owner-and-agent-callers.mjs`. No other file: `bin/fgos.mjs` keeps passing
`--approve` to `answerWorkflow`, whose meaning becomes "grant through the door".

## Requirements

1. **Answer.** `answerWorkflow` with `approved` true calls `gateGrant({ subject: { kind: 'workflow-step', ref:
   'case:<run>#<step>', digest: stepSubjectDigest(...) } })` **before** taking the advance lock. A refusal
   (`answer-not-owner` for a caller with an agent CLI among its ancestors, or the MCP channel) stops the verb and
   writes no round. On success the round records `approved: true` and `grant: <q-id>`; the drain copies both into
   the ledger's `gate.answer` payload. A clarification (no `--approve`) is unchanged.
2. **Rounds.** `roundProblem` refuses a round that says `approved: true` without a `grant` (a hand-written round no
   longer settles a gate); the rendered answer file says "Approved: yes (grant q-...)". The fold and the other
   readers of `approved` stay as they are. Consumed ledger events are history and are not re-judged.
3. **Admission (the authority).** `human-consent` keeps its milestone checks and, when they pass, calls
   `gateRequire` once with the current digest, so a milestone reached without a door grant (an older round, or a
   forged file) is still refused. A door refusal maps to the same three names (`consent-missing`,
   `consent-stale`, `consent-subject-unknown`), so `APPROVAL_REFUSALS` and every message stay. The call is made
   before any lock the admission path holds (a spawn under the Work state lock is refused loudly by the hot guard).
4. The dispatched-worker refusal in `recordAnswer` stays (it names a different rule: a worker never answers).

## Steps

1. Answer path: grant before the lock; round fields `approved` and `grant`.
2. `roundProblem` refusal of an approval without a grant; rendered answer file and receipt.
3. Admission `require`.
4. The two caller helpers in `test/helpers/owner-and-agent-callers.mjs`; tests: move the consent-refusal cases to
   the door's proof where they duplicate it; keep the wiring cases.

## Tests

| Retired or rewritten | Now owned by |
|---|---|
| consent-missing / consent-stale / consent-subject-unknown rule cases in `test/workflow/case-admission.test.mjs` that only test the refusal logic | `packages/human-gate/rust/tests/require.rs`; `case-admission.test.mjs` keeps one wiring case per refusal name passing through admission |
| `test/workflow/stale-approval-reapproval.test.mjs` digest-change cases | `packages/human-gate/rust/tests/frame.rs` (digest mismatch); the file keeps one end-to-end case through `workflow answer --approve` |
| `workflow answer --approve` cases that assume any caller may approve | the same files, rewritten. The test runner itself may run under an agent CLI, so owner cases start the verb as an orphaned background subshell and the agent case through a copy of `/bin/sh` named `claude`, the two helpers of `apps/fgos/tests/git_recover_confirm_dead.rs` mirrored once in `test/helpers/owner-and-agent-callers.mjs` (reused by phases 8 and 9). New cases: an agent caller is refused and leaves no round; a round file written by hand with `approved: true` and no grant does not settle the gate |

## Verify

```bash
node scripts/run-tests.mjs test/workflow/case-admission.test.mjs test/workflow/case-admission-port.test.mjs test/workflow/stale-approval-reapproval.test.mjs test/workflow/workflow-runner-cli.test.mjs test/workflow/playbook-proposer.test.mjs
rg -n "gateRequire|gateGrant" src/workflow
```

Pass: tests green; the `rg` shows `gateGrant` in `case-verbs.mjs` and `gateRequire` in `case-admission.mjs` only.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| A case approved under the old flag but not yet past its guarded step is refused after upgrade | M x M | Fails toward asking (`consent-missing`); the owner guide lists open cases (`fgos workflow status`) to re-approve once |
| A terminal opened inside an agent's tmux looks like an agent | M x L | The refusal names the ancestor; the owner answers from the dashboard question instead |
| `require` spawns under a lock | M x H | Called before locks; hot guard refuses loudly; the wiring tests run the real path |

## Rollback

`git revert` of the phase commit. New rounds still carry `approved`, so the previous release reads them as it does
today and ignores the extra `grant` field; no case re-asks after a rollback.

## Deviations (implementation, 2026-12-14)

- **Grant reuse.** `answerWorkflow --approve` first asks the door's `require` for the step's subject at the current
  digest; a grant that already covers it is cited (its q- id goes on the round), and only when none exists does the
  caller grant (`gateGrant`). The owner may grant once (terminal, dashboard, Claude hook) and any caller then records
  the answer under that grant; a fresh grant still needs a caller with no agent CLI ancestor. Tests grant once as the
  owner (`grantWorkflowGateAsOwner` and `answerWorkflowAsOwner` in `test/helpers/owner-and-agent-callers.mjs`, a real
  orphaned process) and keep calling `answerWorkflow` in-process.
- **Order against `advance`.** The door is asked after `advance` is tried, not before: `advance` is the case's kernel
  mutex, not the Work state's hot lock (the hot guard does not cover it), and taking it first repairs a torn ledger
  tail before the case is read. A refusal still writes no round. The worker, `gate-unknown` and `gate-not-parked`
  refusals come before the door is asked, so each keeps its own name.
- **`gateRequire` lives in `case-admission.mjs` only**, behind `doorConsent(mainRoot)`, the `requireConsent` port that
  `admitProposal` and `recheckReservation` take; `case-verbs.mjs` reuses it for the grant lookup. `admitProposal` stays
  a predicate over its inputs; without a port no consent is held (fail closed). `case-admission-port.mjs` (outside the
  footprint, two lines) passes the port.
- **Receipt.** The `gate-answer` receipt carries `stepId` as well as `grant`: admission names the door subject
  `case:<run>#<step>` from the gate answer that reached the milestone, at the milestone's digest.
- **Door refusal names in admission.** `consent-stale` and `consent-subject-unknown` pass through; every other door
  answer (`consent-missing`, `grant-outside-frame`, no host) reads `consent-missing` with the door's text.
- **Tests.** The milestone-level consent rules in `case-admission.test.mjs` stay (stale and unknown digests are decided
  from the projection before the door is asked; the door's own logic is not repeated there); those cases answer
  through a granted port, and one wiring case runs the real door (missing, stale for another digest, granted). Both
  `stale-approval-reapproval.test.mjs` cases stay, end to end through `answerWorkflow`. The footprint also covers
  `test/git/e2e-consumer-noncoding.test.mjs` and `test/helpers/playbook-observable-order.mjs` (approve sites).
- **Closed (follow-up, 2026-12-15): the drain asks the door.** `roundProblem`, the one predicate the answer verb and
  the drain share, asks the door's `require` (the `requireConsent` port, default `doorConsent(mainRoot)`) for an
  approved round once its other checks pass, at the step subject and the digest the round approved. The drain is the
  one place a round becomes `gate.answer`, so a gate with no `human-consent` rule no longer settles on a planted round
  naming a well-formed q- id the door never granted; the round stays, is listed in `refused` with the door's code
  (`consent-missing`, `consent-stale`, ...), and, because the answer verb's live filter uses the same predicate, does
  not block the owner's real answer. The door is called under `advance` (the case's kernel mutex, as the answer verb
  and admission already do), only for an approved round not yet on the ledger. The door does not compare the round's
  q- id with its grant: the door's grant for the subject is the authority. Proof: `test/workflow/case-runtime.test.mjs`
  "an approval is folded only under a grant the human gate door holds ..." (real door in a repository: a forged q- id
  is refused `consent-missing`, then the owner grants through a real orphaned process and the same round folds). The
  round-rule cases of that file pass a granted port, as `case-admission.test.mjs` does; its first case now drains
  explicitly (the fixture has no repository, so the drain taking `advance` makes is refused by the real door).
- **Open conflict (red test, needs a decision).** `test/git/e2e-consumer-noncoding.test.mjs` "business-discussion
  completes in a directory that is not a repository" fails: owner decision 2026-10-18 (Git plan Q1, spec §18 item 8)
  lets a read-only Workflow run outside a repository, but the door's stream and the questions store need one, so
  `answer --approve` there is refused `event-store-no-repository` and the gate cannot be approved. Not worked around
  (an unguarded fallback outside a repository would be a second consent source); the choice goes to the lead/owner.
  Prior art checked 2026-12-15: no store outside a repository exists. Event Store spec (topologies section) refuses a
  non-repository directory with `event-store-no-repository` and states it adds no second, non-git storage form; the
  questions spec passes the same refusal through (its hook only falls back to a per-machine read view, never a write);
  the state root (`~/.local/state/fgos`) holds machine id, locks and caches, no event stream; `git log -S` finds no
  user-level or global event store. Git spec §18 item 8 adds "nothing creates one" (no repository is made for the
  run). Every fix therefore narrows that owner decision or builds a new mechanism, so it is a decision question in the
  follow-up report, not built here.
