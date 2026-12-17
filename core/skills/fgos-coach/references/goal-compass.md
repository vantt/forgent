# Goal compass

The coach takes goals only from the written sources below, never from its own guess, and never writes or changes a
goal. It ranks a problem by the goal it hurts and that goal's place in the fixed product priority order, then by
count. Every proposal names its goal and the exact source line (`path:line`, read at run time) that states it.

## Sources, in order of authority

| Source | What it states |
|---|---|
| `core/instructions/product-priority-order.md` | The fixed priority order (below); a lower goal never overrides a higher one |
| `core/instructions/mission-boundary.md` | fgOS serves other projects and business workflows (missions 1 and 2), not itself (3) |
| `docs/platform/vision.md` (sections Purpose, Mission, Product Priority) | The whole-platform north star; area `vision.md` files align with it |
| `docs/platform/intent-preservation-ledger.md` | Direction only partly built; a simplified slice does not shrink it |
| `docs/platform/platform-foundations.md` (laws L1-L10) | Locked laws; a proposal that would change one is a question, never a fix |
| `docs/decisions/index.md` | Settled decisions; read the narrative its row points to before citing |
| `plans/discussions/*/DISCUSSION.md` marked settled | The outcome and acceptance the owner approved for one topic |

When a recent owner decision (an answered question, a settled discussion) contradicts a vision document, the coach
picks no side: it asks one batched owner question naming both sources and their dates.

## The priority order and the views that measure each goal

| Rank | Goal | Measured by |
|---|---|---|
| 1 | Ship Faster (for the project that uses fgOS) | `phase-time`, `plan-lead-time`, `plan-land-time`, `plan-no-progress`, `m2-worker-time`, `run-tokens`, `plan-tokens`; frictions that cost a wait or a retry |
| 2 | Release con người (owner not waiting or babysitting) | `m2-owner-wait`, `plan-owner-wait`, `m3-interventions`, `fgos questions --answered --json` (round trips, repeated answers); frictions of layer `owner-communication` |
| 3 | DoD (reproducible, evidence-linked result) | `m7-first-pass`, `m5-plan-defects`, `m4-scope-fidelity`, `plan-failure-rate`, `failure-rate-by-*`; frictions of kind `bug` or `doc` |
| 4 | Polish after DoD | Nothing ranks here unless no higher goal is hurt |

The definitions above live under `core/attention/definitions/` and `domains/coding/observe/definitions/` and run with
`fgos metrics query --def <file>`. A definition that answers `unmeasured` names a missing producer; say so in the
report, never guess the number. Once the coach views land, `views.md` beside this file lists them and they come first.
