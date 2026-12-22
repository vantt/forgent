# Dispositions of review and validation findings

Decisions here refine the phase briefs; an implementer follows them.

## Run frame

The owner chose option A of `q-enb4imwo32` in the lead's chat on 2026-12-22 22:51 (+07): one case, at most 14 runs, 6 of
them writing. Case `wf-run-1797954749872-e5debf7b`. The owner granted
`validateApprove` the same evening (`fgos gate require` answers `granted`).

## Ambiguity pass (unit-run-1797954758178-538b0a17)

| Finding | Disposition |
|---|---|
| The run frame is still open | rejected: approved, see above |
| Below the disk floor a symlink to a tagged cache loses entries through the link | accepted. Confirmed by reading `trim_to_budget_and_floor` and `size_of`. Phase 1 step 2 and its test now say that a symlinked cache is never trimmed |
| Phase 2 does not say what follows when the wiring test skips itself everywhere | accepted. It must run outside a sandbox before the land |

## Validation pass 1 (unit-run-1797954824202-0e827a0a, settled `findings`; producer READY WITH CONSTRAINTS, reviewer pass, red team findings)

| Finding | Disposition |
|---|---|
| The producer's claim has no `assessment.verdict` | accepted: a defect of the claim, not of the plan; the rerun must carry it |
| The claim says GitNexus is unavailable | accepted. `fgos dispatch decide --for impact-analysis` answers `in-process` and present, but `gitnexus status` says stale (index of 2026-11-30, commit e877495, far behind HEAD). The posture is Degraded, and the callers below come from `rg` on the current code |
| Head caches already get the tag when they are mounted (`resolver.rs:720`) | accepted as a fact plan.md leaves out. It changes nothing: seat and release caches are still created without it, and the shared trim marks every kind |
| The authority map is not evidenced | rejected. `fgos coding authority locate` searches words, it does not judge a map; `fgos coding authority check --all` gives 0 violations and every changed function already lives in the component the map names |
| The wiring test skips itself under confinement | already settled above: it must run outside a sandbox before the land |

Callers, by `rg` on the current code:

- `trim_shared_to_budget_and_floor`: only `trim_land_target`.
- `trim_land_target`: `worktree.rs` (targets answer, worktree remove) and `sweep_targets`.
- `sweep_targets`: only `tend_disk`. `trim_json`: only `trim_land_target`. `mark_head_dir`: only `reap`.
- `in_use_by_process`: `trim_land_target` and the target listing that `reap` uses, so the wider in-use rule also keeps a
  lane or head target from being reaped while cargo runs its tests. That is the wanted direction.

Every caller is inside the plan's footprint.
