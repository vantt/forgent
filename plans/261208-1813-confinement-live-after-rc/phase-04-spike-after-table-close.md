# Phase 4: Two-peer spike, after table and close

Parked: rows ran; core criteria 2-4 unmet (npm smoke EROFS in the cage, probe gaps, reverse mail not sent): close as named debt or wait for p-sqoycz664j; lifts: q-wq56vloqrf

Capability: `code:test` (live spike), then documentation of results.

## Inputs

- `plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md`, section "Owner: verify live".
- Reports of phases 1-3 under `plans/261208-1813-confinement-live-after-rc/reports/`.
- `plans/261124-1853-confinement-to-rust/reports/integration.md` (before table, land section).
- `plans/backlog/p-dtvtgigpcf-*.md`, `plans/backlog/p-mle4cta4rt-*.md`, `plans/backlog/p-oqs75qwyco-*.md` (read only).

## Footprint

`plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md`,
`plans/261124-1853-confinement-to-rust/reports/integration.md`, `plans/backlog/p-dtvtgigpcf-*.md`,
`plans/backlog/p-mle4cta4rt-*.md`.

## Steps

1. Spike (in the confined supervisor head of phase 2, executor supervisor; it holds `peers` and a shell): `T=$(mktemp -d)`;
   record `ls ~/.claude/sessions` for later comparison. Run spike steps 1-3 of the spike report exactly: the bwrap
   stand-in command, then two real Claude Code sessions A (host) and B (under `bwrap ... --unshare-pid`) with
   `CLAUDE_CONFIG_DIR=$T/a` and `$T/b` and a shared `XDG_RUNTIME_DIR=$T/run`; from B run ListAgents and SendMessage to A;
   repeat without `--unshare-pid`; read `cat $T/b/sessions/*.json` for `pid` and `pidDomain`; run the `strings ... |
   grep -c unreachable-namespace` check. A live account is spent: run it once per variant.
2. Confirm `ls ~/.claude/sessions` is unchanged, remove `$T` by its exact path, write `reports/two-peer-spike.md`
   (variant, expected, observed, CODE-versus-LIVE verdict, whether `p-oqs75qwyco` stays open).
3. Fill the after table in `integration.md`, beside the before table: one row per live item (probe in both heads,
   cargo and npm smoke in both, friction, mail, `questions answer`, two-peer spike), each linking its report. Edit the
   file's land section only by adding a closing line that points to this plan.
4. A failed row traced outside the cage (criterion 7) is listed with its comparison; the supervisor asks the
   secretary for a backlog row.
5. Close `p-dtvtgigpcf` and `p-mle4cta4rt` in the plan's last land, citing this plan (same land that sets the plan
   `done`, which the backlog drift check accepts since the umbrella plan's close-land fix). Report the `p-oqs75qwyco`
   verdict to the supervisor; do not edit it here.

## Verify

`reports/two-peer-spike.md` exists with both variants, the after table has no unexplained failed row, and
`node scripts/plan-contract-check.mjs --plan plans/261208-1813-confinement-live-after-rc` exits 0. Pass: all three.

## Rollback

Revert the `integration.md` and backlog row edits and delete `reports/two-peer-spike.md`; `rm` the `mktemp -d` path.
