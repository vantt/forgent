# Phase 1: Gate: rc activated and contains the branch

Done 2026-12-08: rc.15 activated and contains 180703e57d (reports/activation.md).

Capability: `code:test` (read-only checks).

## Inputs

- `plans/261124-1853-confinement-to-rust/reports/lead-261208-1031-confinement-closing-report.md` (named debt).
- `.fgos/installation/activation.json` (artifact digest, `pinSnapshot.projectRuntime.releaseVersion`).
- The rc tip sha that lead:SUPERVISOR names in its answer to the `coordination-help` raise.

## Footprint

`plans/261208-1813-confinement-live-after-rc/reports/activation.md`.

## Steps

1. Raise once: `fgos supervisor raise --kind coordination-help --ref plan:261208-1813-confinement-live-after-rc
   --reason "rc containing 180703e57d activated?"` (lead). The phase stays parked until the supervisor answers with
   the rc version, its tip sha and the activation.
2. On the answer, read `.fgos/installation/activation.json`: record `activationId`, `artifactDigest` and
   `releaseVersion`.
3. Run `git merge-base --is-ancestor 180703e57d <rc tip sha>`; exit 0 is required.
4. Confirm the running heads use that release (`fgos session list`); a head started before the activation is rotated
   by the supervisor (`fgos session rotate`, reason `release`) before phases 2 and 3 start.
5. Write `reports/activation.md`: digest, version, tip sha, ancestry result, head list.

## Verify

`git merge-base --is-ancestor 180703e57d <rc tip sha>` exits 0 and `reports/activation.md` holds the digest that
`activation.json` shows. Pass: both true. Exit non-zero: the rc is not the one this plan waits for; stay parked.

## Rollback

Delete `reports/activation.md`.
