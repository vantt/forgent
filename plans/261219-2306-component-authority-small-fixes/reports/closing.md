# Closing report: component-authority small fixes

Phases 01, 02 and 04 are done and on main, each after its own `fgos coding verify`. Phase 05 is withdrawn and phase 03
(this integration) is done. The owner answered A to q-wlxtbhslmg on 2026-12-20: close the plan on the evidence that
exists, narrow criterion 4, drop criterion 10, keep p-iumxmviudu open.

## Evidence per row

| Row | Closed by | Evidence |
|---|---|---|
| p-43k6sgxn66 (approval by a settled decision) | phase 01 | `declare --approved-by discussion:<ds-id>#<D-ID>`; owning tests in `domains/coding/rust/src/authority/declare.rs` and `host.rs` |
| p-cpqkxefwga (worktree locate proof) | phase 02 | extended test in `domains/coding/rust/tests/authority_verb.rs` |
| p-xpd3c42wr7 (architecture-gate remainder) | evidence | `reports/authority-check-all.json` (2026-12-20): ok, 0 problems, 0 unchecked, no path under `packages/run-supervisor/` among the violations; `decision-question.mjs` and `work-dispatch.mjs` are absent from `packages/component-authority/model/`; the hexagon order decision is recorded in `docs/platform/component-authority/spec.md` |
| p-xtgvunuvxy (boundary docs cleanup) | phase 04 | `reports/phase-04-line-counts.md`, `reports/phase-04-inbound-links.md`, `reports/phase-04-live-facts.md` |
| p-imqzfvepfo (parent) | the above | |
| p-bvyl3pda2x | split out | locked decision "Crate root chỉ khai module ..." (see the spec); carries `depends-on p-y6kt3hpykj` |

## Criterion 4, narrowed by the owner

`authority check --all` still answers 1 violation: `packages/questions/rust/src/lib.rs` (domain) depends on
`packages/event-store/rust/src/lib.rs` (infra). It is outside this plan and new work, so it has its own row,
**p-cp5ucx45gk**. Criterion 4 as narrowed holds: no violation under `packages/run-supervisor/`, no problem, no
unchecked, no `changesNothing` exception.

## Live facts of phase 04 (criterion 9, debt-ok)

All three items are settled: two by documentation changes on main (`e721cd7cc1`: the event versus signal paragraph in
`docs/platform/event-store/spec.md`, the "row before code" sentence in `docs/platform/component-authority/spec.md`),
one split into **p-retotwhoq4** (the five reserved words need an owner direction). The row p-f7u5gghxz5 that carried
the list closes with this plan.

## Named debt

- Criterion 10 (retire the model row `platform-foundations`): the `declare --update` door refuses status `retired`.
  Phase 05 is withdrawn. Row **p-iumxmviudu** stays open, owner `secretary`, listed under `keepOpen`.
- The questions-to-event-store violation: row **p-cp5ucx45gk** (not a source row, so it is not under `keepOpen`).

## Closing gate

`fgos coding verify --base origin/main` on the plan branch (docs and plan files only). Trunk red that is not this
plan's: `check-decision-citation-drift` on `plans/backlog/p-e6l64hhbvn-*.md` (another session's row).
