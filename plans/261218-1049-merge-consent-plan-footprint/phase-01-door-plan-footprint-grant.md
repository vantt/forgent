# Phase 1: The door grants a merge inside an admitted plan footprint

Capability: `code:implement`

## Inputs

- `ops.rs`, `tests/require.rs` and the spec as they stand after plan `261218-1049-questions-gate-answer-boundary`
  landed (no `gate grant --ask`); this phase starts only after it.
- `plans/261218-1049-merge-consent-plan-footprint/plan.md`: Outcome, Decisions D1, D2 and D4, and criteria 1, 2 and 4.
- `docs/platform/human-gate/spec.md` sections 1, 2, 5, 6, 8 and 12.
- `packages/human-gate/rust/src/decide.rs` (`decide`, `risk_class`, `risk_reasons`), `subject.rs` (`Hint`),
  `frame.rs` (`path_in`), `risk.rs` (`risk_of`, `PathClass`), and `ops.rs` (`merge_consent`, where the
  `human-gate.auto` event is written).
- `packages/human-gate/rust/tests/facts.rs` and `tests/require.rs`, the owning proofs of the decision and the record.
- `.fgos/config.yaml` `riskPaths.classes` and `core/config-standard/riskPaths.yaml`: every pattern shape D2 must handle.

## Footprint

- `packages/human-gate/rust/src/decide.rs`
- `packages/human-gate/rust/src/subject.rs`
- `packages/human-gate/rust/src/ops.rs`
- `packages/human-gate/rust/src/lib.rs`
- `packages/human-gate/rust/src/project.rs`
- `packages/human-gate/rust/tests/facts.rs`
- `packages/human-gate/rust/tests/require.rs`
- `docs/platform/human-gate/spec.md`

## Steps

1. Run impact analysis on `decide`, `Hint` and `merge_consent` (upstream) and note the blast radius in the phase
   commit message body.
2. Add to `Hint` one optional field, the approved scope: its path globs and a text naming its source (D5). No
   coding word (plan, footprint, backlog) enters the crate. It stays `#[serde(skip)]` like the rest of `Hint`: the subject's contract does not change.
3. Write the pure "names a class" rule of D2 beside `risk_of` (or in `decide.rs` if it stays private): an entry
   names class C when it is a concrete path matched by C, or a glob whose literal prefix lies inside the literal
   prefix of one of C's patterns. Reuse `fgos_write_scope`'s literal-prefix reading if it has one; do not write a
   second glob parser.
4. In the `SubjectKind::Merge` arm of `decide`: when the diff is `high`, the hint carries an approved scope, there are
   no deletes and no outside reach, every write matches a scope entry (`frame::path_in`), and every high class
   the writes match is named by some scope entry, the verdict is `auto`. Raised reasons still ask. In every other case the
   reasons are exactly today's.
5. In `merge_consent`, when the verdict is `auto` because of the approved scope, record `human-gate.auto` with one `reasons`
   entry `approved-scope:<source>`. An ordinary low-risk `auto` keeps empty reasons. The projection copies an
   auto's reasons onto its policy grant (`project.rs`, `Grant.reasons`, left out when empty) so `show` displays it.
6. Extend `tests/facts.rs` (the owning proof of the merge decision) with the cases of criterion 1 (inside and named: auto; one write outside: ask; one
   delete: ask; class reached only through `packages/**`: ask; no approved scope: ask as today) and a table case over
   every class pattern of the bundled standard and this repo's config (one naming entry, one wide glob each).
   Extend `tests/require.rs` so the recorded auto carries the basis entry and `show` displays it. Each new test
   names its behaviour and says in one line why no existing test proves it.
7. Update `docs/platform/human-gate/spec.md`: section 5 (the merge rule with the plan footprint), section 2 (the approved scope), section 6 (replace the retired Node Iron Law paths with the live `iron-law` patterns from
   `.fgos/config.yaml`), section 8 (the merge row), and section 12 with one decision entry for D1 to D5, D4 giving the reason the Iron Law stays separate
   and naming row p-mi3rofswm7.

## Verify

```bash
cargo test -p fgos-human-gate --test all
fgos coding test run --base <branch point>
```

Pass: both green; the new cases fail on the branch point (no plan rule there) and pass here.

## Rollback

Revert the phase commit. Nothing outside the crate and its spec reads the new `Hint` field until phase 2.
