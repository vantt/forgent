# Phase 2: Bound the pi seat's output tokens

Row: p-h4iivn52op (second defect only; the 402 walk-on is fixed by plan 261201-1536). Capability: `code:implement`. Owning proof: the facts report for the documented setting (a how-to cannot have a unit test); if a launch flag is found, `cargo test -p fgos-execution` config-standard parsing tests own the new arg.

## Inputs
- `backlog/p-h4iivn52op-a-pi-seat-that-gets-http-402-ends-the-fallback-walk.md` and `plans/261201-1536-provider-stop-moves-the-walk-on/reports/lead-261202-0800-provider-stop-closing.md` (criterion 5).
- `core/config-standard/runner.yaml` pi invocations (`pi-cli-bwrap`, `pi-herdr-bwrap`, lines near 99, 146, 190, 330, 353) and the `credentialStore.files` list that already carries `models.json`.
- `docs/platform/agent-confinement/spec.md` (credentialStore section, near line 907).
- Installed pi on this machine: v1.4.0, `pi --help` (no max-token flag found 2026-12-08). pi's own docs live in its install directory and are blocked for agents by the scout hook; use `pi --help` and the pi changelog text the host exposes, or ask the lead to read them.

## Footprint
`docs/platform/agent-confinement/spec.md`, `core/config-standard/runner.yaml` (only if a flag or env exists), `backlog/p-h4iivn52op-a-pi-seat-that-gets-http-402-ends-the-fallback-walk.md`, `changelog.d/261208-1153-pi-output-bound.md`, `plans/261208-1153-p1-stability-and-ci-group2/reports/pi-facts.md`.

## Steps
1. Facts, in `reports/pi-facts.md` with the pi version: (a) does `pi --help` or an environment variable offer an output-token cap; (b) does a per-account `models.json` accept `modelOverrides.<model id>.maxTokens` (the doc says `maxTokens` is a models.json field) and does a pi run with it send that bound; check with a throwaway `PI_CODING_AGENT_DIR` under `${TMPDIR:-/tmp}/fgos-work/`, never an account directory. Quote only what you observed.
2. If (a) is yes: pass it in the pi invocations' `args` in `runner.yaml` and stop.
3. Otherwise add to the confinement spec, next to the `credentialStore.files` description, a short subsection: why an unbounded request turns a low OpenRouter balance into a refusal of every request, the exact `models.json` snippet for the models the pi seats use, that the file belongs to the account owner, and the pi version checked.
4. Mark the row `done` with a Notes line pointing at the spec section, or narrow its Why if only part holds. Add a `- Changed:` changelog fragment.

## Verify
`node --test test/scripts/doc-health.test.mjs` passes (links and headings); `reports/pi-facts.md` exists and names the pi version. If `runner.yaml` changed: `cargo test -p fgos-execution` and `node --test test/config` pass.

## Rollback
Revert the spec section, the row status line, the changelog fragment and (if touched) the `runner.yaml` arg.
