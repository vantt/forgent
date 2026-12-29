# Phase 8: Integrate, activate, configure, measure

Capability: `code:implement`, run by the lead. Criterion 8.

## Steps, in this order

1. Combined tree: `fgos coding verify --base main`; land.
2. Proof on a project that is not fgOS: a scratch repository with shell checks only and its own `.fgos/config.yaml`; run a
   red verify twice and record the `branchPoint` fields in `reports/`.
3. The release owner activates a release that carries phases 2 to 7 (not a step of this plan).
4. Only then set in `.fgos/config.yaml`: `release.gate.ceiling: 2`, `release.gate.memoryPercent: 40`, and
   `verify.reuse: true` if D1 was approved. Add the new keys to `references/verify-setup.md`, the specs and `changelog.d/`.
5. Measure the next red run and the next two overlapping verifies from their evidence and tickets; write `reports/`.

## Corrections from the reality check (binding, override the steps above)

- Step 4's ceiling change is not made: `release.gate.ceiling` stays 1 in the fgOS config.
- Raise the gate ceiling only when no attempt of an older release is still alive.
