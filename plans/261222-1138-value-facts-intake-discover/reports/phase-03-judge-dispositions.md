# Phase 3: dispositions of the judge findings

Case `wf-run-1797925495871-e33c279e`, judge unit `unit-run-1797925496540-df9b6b44` (clear, no owner question).

| Open choice | Decision |
|---|---|
| What `options-missing` covers | Only a question that ends with no options at all. An out-of-range count or a builder error keeps `malformed`. |
| Where the test that pins the ids to `value.rs` lives | `apps/fgos/tests/choose_verb.rs`, because phase 7 deletes `value_classify.rs`. |
| Where "caller options win" and `options-missing` are proven | `packages/choice/rust/tests/kinds.rs`; the verb has no options flag. |
| How `value_classify.rs` uses the builders | It asks the kind and passes no options of its own; no second definition stays. |
| Whether the `choose` help names the `row-*` kinds | Yes, in the sentence that lists the reasons, with `options-missing` added. |
| Stale comment in `core/choice/kinds.yaml` | Corrected in this phase. |
| Two filters in the verify command | `cargo test -p fgos --test all -- choose_verb value_classify`. The lead runs the `fgos` tests outside the sandbox. |

`row-effort` and `row-risk` keep their options (criterion 2), although D10 leaves them without a caller in this plan.
