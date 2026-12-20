# Closing report: supervisor and lead self-driving

All nine phases are done and on main; the phases landed one by one (no plan branch), each after its own
`fgos coding verify --base origin/main` with plan-contract, authority, fmt and citations at exit 0. The only red in
the tests step was the environment-only node test `business-discussion completes on a detached HEAD ...`
(`asker-unresolved` inside verify; it passes alone), which is trunk red, not this plan's.

## Evidence per merge-provable criterion

| Criterion | Phase | Main commit | Owning proof |
|---|---|---|---|
| 1 wake holds at max leads | 02 | `7fecdc7edf` | `packages/supervision/rust/tests/wake.rs` |
| 3 parked-only plan yields no lead need | 01 | `5c60c90119` | `packages/supervision/rust/tests/sources.rs` |
| 4 `headName` from the recorded lead | 01 | `5c60c90119` | `packages/supervision/rust/tests/portfolio.rs` |
| 5 dead-runner ticket closes `runner-gone` | 04 | `b7f142de24` | `head_ticket.rs`, `apps/fgos/src/wiring/supervision.rs` |
| 6 `session type` accepts `<role>:<step>` subjects | 04 | `b7f142de24` | `apps/fgos/tests/supervision_verbs.rs` |
| 7 Claude 2.1.353 pinned from a real frame, one version list | 05 | `1690aef179` | `typed_wake.rs`, `nudge_typed.rs` |
| 9 `build:skills` reads back the compiled rules | 06 | `aa056bf1f5` | `test/setup/instruction-projections.test.mjs` |
| 10 supervisor `--delivered-to` allows `main` and `*/plan` | 07 | `6682d9a54d` | `permissions.rs`, `forwarder.rs` |
| 11 fgos-lead skill rule | 08 | `2be5cdc96f` | `test/setup/skill-wrappers.test.mjs` |
| 13 keeper idle reason recorded once per change (debt-ok, met) | 03 | `4eaf01bf0f` | `packages/supervision/rust/tests/standing_order_source.rs` |

## Named debt

Four `[core][live-proof: supervisor]` criteria need an activated release and live events; each stays as its own
open source row (listed under `keepOpen`), owner `supervisor`:

- Criterion 2 (24-hour wake window, nothing-admissible under half): `p-bzx55qofsm`.
- Criterion 8 (`session type` and `mailbox send --wake` reach an idle lead): `p-7r4yxkqx3e`.
- Criterion 12 (a lead run hands a phase to a worker chosen by the rule): `p-56oslt7ejt`.
- Criterion 14 (hourly review findings on the queue; a keeper tick starts the next planner): `p-7b6bx27ggp`.

The supervisor records their event ids in `reports/live-proof.md` after a release carrying this plan is activated.
A local release carrying all phases was staged and activated on the owner's machine on 2026-12-20
(digest `e27d4d642cb7`), so the live windows can start from there.
