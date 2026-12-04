# Phase 8: CI audits the gateway's dependencies

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Row: `p-7e41b0d3`.

## Inputs

- `plan.md` Outcome 8, criterion 9.
- `Cargo.toml` near 44-46 (the gateway is excluded from the workspace); `.github/workflows/ci.yml` near 426-430 (the
  deny step runs on the workspace only); `.github/cargo-deny.toml`; `apps/fgos-gateway/Cargo.toml`, `Cargo.lock`.

## Files it may write

`.github/workflows/ci.yml`, `.github/cargo-deny.toml`, `apps/fgos-gateway/Cargo.toml`, `apps/fgos-gateway/Cargo.lock`,
its report.

## Steps

1. Run `cargo deny --manifest-path apps/fgos-gateway/Cargo.toml --config .github/cargo-deny.toml check advisories bans
   sources` (needs network for the advisory database). Fix each finding by a lock update where a fixed version exists;
   otherwise record an ignore with its reason in the config.
2. Add the same deny call for the gateway manifest to the CI job, after the workspace step.
3. If the run cannot reach the network from the phase's sandbox, the lead runs step 1 through the integration gate
   and the report says so.

## Verify

The command of step 1 exits 0; `cargo build --manifest-path apps/fgos-gateway/Cargo.toml` still builds. Pass
condition: criterion 9.

## Rollback

Revert the phase's merge commit.
