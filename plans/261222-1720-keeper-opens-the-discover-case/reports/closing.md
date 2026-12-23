# Closing report: the keeper opens the discovery case of a committed item

Landed on main as `56d8655a1f` on 2026-12-23; the gated tip was `e4b35d537c`, which already held all of main.
Three cases carried the work, each inside an owner answer: `wf-run-1798009278574-eb3c6e2a` (`q-fehn5s65kr`, `q-fvkoe5mo2v`),
`wf-run-1798035388766-75058a6f` (`q-4yftte5mzm`) and `wf-run-1798038993309-9f3b742f` (`q-2ukiccgriy`, `q-tu3n2z4sx2`).

## Criteria

| # | Evidence |
|---|---|
| 1 | `fgos-workflow` projection tests; on the live project the branch's `workflow records` gives 295 `coding/discover` records, all needing the capability `coding:discover` with `maxRounds: 3`, none held (2026-12-23) |
| 2, 3, 4 | `workflow_verbs` tests of `workflow start --item`, run outside a sandbox by the closing gate |
| 5, 6 | `max_discoveries` unit tests and the keeper-pass test of `supervision_verbs`, same gate |
| 7 | the `rg` check finds nothing |
| 8 | `rg` finds the key in the config standard, the schema and the supervision spec; the workflow spec describes the start and its endings. `fgos config check` is still owed: from the lead's sandbox it reads the trunk's project, not the branch, and fails only on the masked private directory. Run it outside after the release |
| 9 | fourth gate, on the landed tree's tip `e4b35d537c` (ticket `c-101455-1798040267900`): `green: true`, `noNewRed: true`; Node, Rust, authority and format all pass |
| 10 | live proof, follow-up below |

## Findings of the case

- Plan validation: ready with constraints, all accepted and repaired (owner approval of `settled` on the trunk, runners with no `maxRounds`, value-facts write rules, past-start count, recovery of an interrupted write).
- First review and first gate: seven findings, all accepted and repaired in `a4f0f15478`.
- Second review, one finding, deferred, not blocking: the proof that an item whose discussion is still being written stays startable sits in `workflow_verbs`, not beside `work_facts` in `supervision.rs`. The behaviour is proven; only the layer differs.
- The case stays without a `child-verified` receipt: its verify ran inside a seat sandbox, which refuses judge and keeper tests. The closing gate is the proof.

## Follow-ups

- Criterion 10 `[live-proof: supervisor]`, row `p-ajqubrukxl`: due 24 hours after the release that carries this plan is activated. Within that time at least one item moves from `item:init` to a discussion with no hand start, and never more than two discoveries run at once.
- `p-qlbwhu5zwd`: nothing starts `coding/investigate` for a committed bug item.

## Owner decision on the refresh and the closing gate

`q-4yftte5mzm`, answered A by the owner on 2026-12-23: at most 2 more writing runs, only to merge main and regenerate
the generated files. The closing gate runs once, on `318b58d65a`; when it shows no new red from this plan, the last
merge is followed by a compile and the related tests a seat can run, then the land, without repeating the gate. This does not hold
when that merge conflicts in a hand-written file. The land's tree is therefore not the gated tree; the release certifies it.

Second closing gate, on `a4f0f15478` (ticket `c-71033-1798023799984`): Node suite, authority and format pass; four Rust tests
red, in `observe` and `run-supervisor`, which this plan does not change. Rerun alone in the lead's session, the writer-id test
failed once and then passed, and the memory-cap test passed; the two fake-herdr tests cannot run there. The third gate decides.

Red-team finding of the merge run (main had moved again): accepted; the last merge under `q-4yftte5mzm` repairs it.

Case `wf-run-1798035388766-75058a6f` carries the last merge (frame 4 dispatches, 2 writing): request judged clear, plan-validated achieved on the second
pass. Findings: red-team "hand-written files changed on both sides" rejected, `git diff --name-only` from the merge base shows only the
mutation census on both sides; reviewer "impact-analysis posture FAIL" accepted, the proof is weak and the compile and tests carry it.

Third closing gate, on `318b58d65a` (ticket `c-91024-1798033470364`): `noNewRed: true`; the Rust suite, authority and format pass,
one Node check is red and labelled inherited. Merge `21870c646a` (main at `3ade3abfed`) carries the same change as the gated branch
outside the mutation census. Main then moved to `07e6271744`, overlapping the census and docs/platform/workflow/spec.md; q-2ukiccgriy asks for
one more case.

The owner answered `q-2ukiccgriy` A: one case of at most 5 dispatches, 3 writing, under the same terms. Case `wf-run-1798038993309-9f3b742f`.

Main then took plan 261223-0703 and `apps/fgos/tests/supervision_verbs.rs` conflicts (both sides appended tests). The owner answered
`q-tu3n2z4sx2` A: keep both test groups unchanged, rerun the closing gate on the merged tree; a later merge that conflicts only in
generated files lands without another gate.

Read-only check of that merge: keeping both groups is right in all three seats. Finding "impact-analysis posture FAIL" (no graph
evidence in a seat) accepted as a weak proof; the compile and the rerun closing gate carry it.

Merge `e4b35d537c` (main at `81acaeb37d`) keeps both test groups: its diff against main removes no line of
`supervision_verbs.rs`, and the lines gone against this branch's side are main's own edits. The fourth gate then passed in full.
