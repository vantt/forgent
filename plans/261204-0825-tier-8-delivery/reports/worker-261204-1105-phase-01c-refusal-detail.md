# Phase 01c — refusal detail: result

Status: DONE (one unrelated test failure noted below).

A failed plan publication now names the refused item and rule from structured data, with no prose parsing.

## Chain
- `apps/fgos/src/wiring/portfolio.rs`: `PortfolioReport.refused_items` is filled where the drift rule fires.
  `CommitIndexError::Invalid { detail, items }` adds the duplicate-id pairs. `backlog_index` returns `land::IndexError`
  `{detail, row_invalid, items}`. The prefix constants are now private to this file.
- `packages/supervision/rust/src/land.rs`: new `RefusedItem {item, rule}` and `IndexError`. `BacklogIndexFn` returns
  `IndexError`. `LandRefusal` gains `items` and `row_invalid`, set by `index_refusal` at both index call sites.
- `apps/fgos/src/wiring/session_write_publish.rs`: the code is chosen from `why.row_invalid` (no `starts_with`).
  `publish_edit` returns `EditRefusal {code, items}`.
- `apps/fgos/src/wiring/supervision.rs`: `admit` passes the list through as `wake::AdmitRefusal`. `claim_planner` reads only the code.
- `packages/supervision/rust/src/wake.rs`: `Admission::admit` returns `AdmitRefusal {code, items}`. The record is
  `publish-failed:<code> item=plans/<dir>/plan.md source=[..] rule=<code>` (unchanged, so the prefix asserts still match),
  then ` item=<id> rule=<rule>` for each pair. An empty list gives exactly the old record.
- Test doubles in `tests/keeper.rs`, `tests/wake.rs` and `tests/land.rs` follow the new signatures.

## Tests
- `portfolio_check`: `the_index_builder_names_the_refused_item_and_rule_as_structured_data` proves
  `[{item: p-rw5iadsp2p, rule: drift-done-item-plan-running}]` and a duplicate-id pair.
- `tests/wake.rs`: a structured refusal records each pair after the code; the existing `a_failed_publication_never_starts_a_lead` still proves the bare-code form.
- Green: `cargo test -p fgos-supervision`, `cargo test -p fgos --test portfolio_check` (21), `cargo test -p fgos --test session_write_publish` (6), `cargo fmt --all --check`.
- `cargo test -p fgos --test supervision_verbs`: 37 pass, 1 fails: `a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error`
  (the notify counter expected 1, got 0; `errors: 2`). It exercises the mailbox notify verb, not admission. I did not run it on a clean tree, so I did not prove it was already failing.
