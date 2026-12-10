# Phase 1 report: land gate runs the diff check again

## Proof that the activated host refuses a violating diff (criterion 2)

Host: the activated `fgos` (0.2.0, release v0.2.0-rc.18), run on 2026-12-09 from a scratch linked worktree at
`main` (49fbe4ef2d). One scratch commit added `import '../setup/bin-discovery.mjs';` to the top of
`src/config/facade.mjs` (a kernel / T1-identity file importing an infra / T9-surface file). The scratch worktree was a
detached checkout and is not part of the delivered branch.

| command | result |
|---|---|
| `fgos authority check --diff <parent of the scratch commit>` | exit 1: `authority check diff: refused; 591 violation(s) (3 new, 1 old)`, naming `[hexagon/port-wiring]`, `[stack/order-downward]` and `[orchestration-ring/order-downward]` for `src/config/facade.mjs -> src/setup/bin-discovery.mjs` |
| `fgos authority check --diff HEAD` (no new edge) | exit 0: `ok; 591 violation(s) (0 new, 0 old)` |
| `fgos authority check --diff '{base}'` (the literal word) | fails: `'{base}' does not name a commit of this repository`, so the gate needs the land door to substitute `{base}` |

The verb exists on the activated host, takes `--diff <rev>`, refuses a new violating edge naming it, and passes a clean
diff. The literal-word result is the 2026-12-07 failure mode; whether the activated land door substitutes `{base}` is
what the release activated 2026-12-09 11:10 changed, and it is observable only at land (see below).

## Change

`.fgos/config.yaml` `land.gates`: one entry `fgos authority check --diff {base}`, `when` `src/**`, `bin/**`,
`packages/**`, `apps/**`, `domains/**`, placed after the plan-contract gate, with the `@fgos:why` of commit `1feceaae4`
plus this plan's question id. Changelog fragment `changelog.d/261209-1124-component-authority-land-gate.md` (named per
`changelog.d/README.md`; the plan footprint listed the same file without the timestamp prefix).

## Left for the land machine

- Criterion 1, second half: the land of this branch must list the gate in its outcome. This branch changes only
  `.fgos/config.yaml`, `changelog.d/` and `plans/`, so the gate's `when` globs do not match its own paths and it will not
  run on this land. A landed path under `src/`, `bin/`, `packages/`, `apps/` or `domains/` is needed to see it; the
  first code land after this one is the live proof. If that land is refused with the literal `{base}` error, revert the
  one hunk (rollback in the plan).
- `fgos config get` does not exist on the activated host (`config show|explain|check ...`); the plan's Verify one-liner
  must be run as `fgos config show land.gates` there. On this branch the file was verified by parsing: exactly one
  entry runs `authority check --diff`.
- The plan's phase is marked parked on `261207-1719-speed-stability-umbrella` (still `ready`, lists
  `.fgos/config.yaml`). This change is one hunk; a collision shows as a land conflict on that file.
