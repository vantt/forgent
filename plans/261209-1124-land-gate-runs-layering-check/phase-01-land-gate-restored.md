# Phase 1: Land gate runs the diff check again

Parked: plan 261207-1719-speed-stability-umbrella holds .fgos/config.yaml; lifts: 261207-1719-speed-stability-umbrella

## Inputs

- `plan.md` of this plan and plan `261209-1119-component-authority-every-stage` Prior art (commits `1feceaae4`, `f4422d831`), criterion 1.
- `.fgos/config.yaml` `land.gates` (about line 326); `git show 1feceaae4 -- .fgos/config.yaml` for the removed entry and
  its `@fgos:why` line.
- Spec §4 (what the land check refuses and reports).

## Files it may write

`.fgos/config.yaml`, `changelog.d/component-authority-land-gate.md`.

## Steps

1. The owner answered q-2afhok23um with A (put the gate back after a proof). Lift only when plan `261207-1719-speed-stability-umbrella` is `done` or no
   longer lists `.fgos/config.yaml` in its footprint.
2. Prove the activated host substitutes `{base}` and serves the verb: in a scratch linked worktree make one commit that
   adds a violating import and run `fgos authority check --diff <its parent>`; it must refuse naming the edge. If it
   fails on the literal word or the verb, stay parked and say why in the phase report.
3. Add back the gate entry after the plan-contract gate, with the `@fgos:why` of commit `1feceaae4` (plan 261205-2102
   D1, owner answer q-ibpo55wijp A) and this plan's question id, using the activated host
   (`fgos authority check --diff {base}`), `when` `src/**`, `bin/**`, `packages/**`, `apps/**`, `domains/**`.
4. Changelog fragment.

## Verify

```bash
fgos config get land.gates --json | jq -e '[.. | strings | select(test("authority check --diff"))] | length == 1'
```

and the land of this phase's own branch shows the gate in its outcome. Pass: both.

## Rollback

Remove the one gate entry (single hunk) and land it; no other state is touched.
