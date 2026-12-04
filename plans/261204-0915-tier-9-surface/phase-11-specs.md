# Phase 11: The T9 specs say what the code is

Capability: `code:implement`. Wave 3, after phases 1-6 and 10. Scan defects D-T9-5 (spec half), D-T9-8; the packaging
spec's stale text.

## Inputs

- `plan.md` Outcome 11, criterion 12; the reports of phases 1-6 and 10.
- `docs/platform/packaging-distribution/spec.md`: header ("Design status: Draft", last reviewed 2026-10-13); near 153
  ("S7 deletes the bridge", yet `src/setup/doctor-bridge.mjs` is live); near 331 and 584 (`fgos setup` text, setup is
  retired).
- `docs/platform/README.md` near 120-126 (portals of retired areas `claude-plugin`, `decision-citation-drift`,
  `ui-spec`).
- `docs/platform/ui-spec/spec.md` near 5 (`status: active`; the row is now an alias of `fgos-gateway`);
  `docs/platform/herdr-web-dashboard/spec.md` (the gateway row's spec; "Carriage only").
- `docs/platform/supervision/spec.md` (the land door section).
- The documentation write door (AGENTS.md): grow the unit that carries the claim.

## Files it may write

`docs/platform/packaging-distribution/spec.md`, `docs/platform/README.md`, `docs/platform/ui-spec/spec.md`,
`docs/platform/herdr-web-dashboard/spec.md`, `docs/platform/supervision/spec.md`, its report.

## Steps

1. Packaging spec: header and review date; remove the retired `fgos setup` text; state the timer `$` rule and the
   activated-release rule once; describe the explicit-version rule, durable `root.json`, the dead-rc-line doctor row
   and the single frontmatter reader.
2. README: drop or mark the retired portals, pointing at the row that absorbed each.
3. `ui-spec` and `herdr-web-dashboard` headers: say they are folded into `fgos-gateway` and what the gateway is today.
4. Supervision spec: `land --catch-up` and the one confined arm.

## Verify

`node --test test/scripts/doc-health.test.mjs`. Pass condition: criterion 12.

## Rollback

Revert the phase's merge commit.
