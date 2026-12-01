# Phase 2 report: model shape, values and every caller

Branch `component-authority-layerings/p02`, worktree
`forgent-worktrees/261127-1247-component-authority-layerings-p02`.

## Baseline (step 1, untouched worktree on main 19b3a1b452)

From the producer's claim of `unit-run-1796122228363-44226b7e`:

- `node --test test/architecture.test.mjs`: 96 pass, 0 fail (with the native addon staged).
- `cargo test -p fgos-component-authority`: 44/44 unit tests; `model_checks` 22/23, with the one failure being
  `host-runtime` and `command-manifest` before the 11 `host-invocation-routing` contracts moved (step 2).

## Host step (step 2)

`fgos authority declare --kind component --row reports/host-runtime-row.json --approved-by q-o2r2zblera --dir <p02>`
was run by the owner side (lead:SUPERVISOR, 17:52) under `q-v6wpep7z2b` = A, because `can-i` answered `ask`
and refused `--dir` for heads. Its five written paths (`components.yaml` and four rendered docs) were dirty
before the unit ran, so the runner did not commit them with `1e7860f76e`; the supervisor commits them
(event `dcc46ab3d1e9b570`).

## After the unit

Producer claim: `cargo test -p fgos-component-authority` 46/46 unit and 23/23 `model_checks`;
`cargo test -p fgos --test authority` 6/6; `node --test test/architecture.test.mjs` 96/96 (same count as
baseline); with `test/report/decision-index.test.mjs` 119/119; `rg LAYER_NAMES|TIER_RANGE|tierNames|tierExceptions`
hits only the old-field refusal and its test.

Independent review (lead's reviewer subagent) re-ran: component-authority 46 + 23, `fgos --test authority` 6,
decision-index 23/23, `authority render --check` drift `[]`, architecture 95/96 with the one failure
`git-addon-not-shipped` (native addon missing in the reviewer sandbox, unrelated).

## Review findings and dispositions

| # | Finding | Disposition |
|---|---|---|
| 1 | Plan, phase and decision ids in a comment of `test/architecture.test.mjs:276-278` | accepted; fix unit `c-34219-1796123711715` |
| 2 | Header comment still names `manifest.tierExceptions` | accepted; same fix unit |
| 3 | `findTierViolations` skips an edge with an unknown tier | accepted; same fix unit |
| 4a | `port` on contract rows added ahead of phase 6, with no owning test | deferred to phase 6 (criterion 4 declares ports and owns their proof) |
| 4b | `declare` refuses a live/designed row missing a declared layering, no declare test | deferred to phase 4 (criterion 8 owns this refusal and its `declare.rs` test) |
| 5a | Schema names the three layering ids by hand | accepted; same fix unit (criterion 2: lists come from the model) |
| 5b | Rule kinds and source values duplicated in Rust and schema without an alignment test | accepted; same fix unit restores an alignment test |
| 5c | No baseline phase report | accepted; this report |

## Land

Fix units `unit-run-1796123820822-9dac7bb9` (findings 1-3, 5a, 5b; run on `claude` after `gemini` returned
`provider-limit`) and `c-52885-1796124498634` (`cargo fmt`, which the first land attempt's gate refused).
After the fixes, the lead re-ran `cargo test -p fgos-component-authority` (46 unit tests, 24 model checks
including the new alignment test), `cargo test -p fgos --test authority` 6/6 and decision-index 23/23. Landed as
`f101b8588e` with every gate green (`run-tests` set including architecture, `cargo fmt --all --check`, selector
export check). The land refreshed `packages/git/contracts/mutation-census.v1.json` itself.
