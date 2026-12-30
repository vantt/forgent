# Phase 1: The mark, the shared rule and the procedure

Capability: `code:implement`. Decisions: P1, P2, P3 of the discussion. Criteria 1, 2, 3, 5.

## Inputs

- `plan.md` of this directory: Facts and Approach. The table of three cases and the report line there are the wording to carry into the texts.
- The discussion §3, §4, §6 (`plans/discussions/ds-tdrfqhgen4-attest-only-registered-units/DISCUSSION.md`).
- `packages/documentation/rust/src/knowledge/resolve.rs`, `src/port.rs`, `src/locate.rs` of the same crate; `apps/fgos/src/wiring/doc_locate.rs` (`answer`,
  `answer_locate`, `linked_checkout`, `human`); `apps/fgos/src/wiring/knowledge.rs` (`Registry`, `attest`).
- Before the texts: `docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md`.

## Files

The footprint of row 1 of the phase table. The skill copies in the three generated trees come from `npm run build:skills`; never edit them by hand.

## Steps

1. **Baseline first.** On the untouched branch point, time ten `doc locate --draft "<one fixed draft>" --json` calls through `npm run fgos:dev --`, after one
   warm-up call and with the index `ready`. Keep the draft, the numbers and the machine load in this plan's `reports/`.
2. **The rule.** In `resolve.rs` add `registered_unit(view, path) -> Option<&Doc>`: the one doc `resolve_doc_path` finds, when its `current_path` is `path`.
   `attest` takes its target from it and keeps every refusal text and the enforcement-off answer. In `tests/knowledge.rs`, extend the resolver test over the
   recorded cases: a path is a registered unit exactly when it resolves to one doc and is that doc's current path.
3. **The mark.** In `port.rs` add `enum Registration { Registered, Unregistered, Unknown }` (kebab-case, `Unknown` the default) and the field `registration` on
   `Candidate` and `MentionAt`; the constructors in `space.rs` and `scan.rs` write `Unknown`. In `locate.rs` add
   `mark_registration(answer, registry: Result<&View, &str>)`: it marks every candidate and mention, judges each path once, and on `Err` leaves `Unknown` and
   adds the reason to `action` through `add_note`. Crate tests: current path, page outside the registry, alias, ambiguous path, unreadable registry; rank and
   order unchanged.
4. **The host.** In the `Locate` arm of `answer` in `doc_locate.rs`, read the registry on a scoped thread beside `answer_locate`, from the main checkout's root
   when the call stands in a linked worktree, then mark before the record is written, so its duration includes the read. An error or a panic of that thread is
   `Err(reason)`. `Registry::view` becomes `pub(super)`. `answer_locate` does not change. `human` shows `[registered]`, `[not registered]` or
   `[registration unknown]` per candidate and prints `action` whenever there is one, not only on a partial answer.
5. **Wiring tests.** In `apps/fgos/tests/knowledge_verbs.rs`: one registry with enforcement on, holding a page with a current path and an alias whose file also
   exists, plus a committed page outside the registry. For each path compare the mark from `doc locate --exact <term>` (mentions need no index) with the answer
   of `knowledge attest`. A second test: a stream the fold refuses gives `unknown` and exit 0. In `apps/fgos/tests/doc_locate.rs`, the existing linked-worktree test
   also asserts a mark on a candidate. The recorded vectors do not change. Stop the index worker a test starts, as `doc_locate.rs` does.
6. **The procedure.** Carry the three cases and the report line into the three sources, then run `npm run build:skills`:
   - `core/skills/_shared/doc-writer-door.md`: step 3 reads `registration` of the carrier; step 5 applies to `registered` and `unknown`; step 6 applies to
     `unregistered`, and its "record a non-engine decision" becomes the report line; step 10 names the line;
   - `domains/coding/skills/fgos-coding-knowledge/SKILL.md`: the hard rule on slips, the slip section (the field `registration` when `unknown`), writer steps 2
     and 3, lead step 1 (the check of an `unknown`);
   - `domains/coding/task-specs/compound-learn.md`: Output and Verify-template.
7. **The specs.** Edit existing sections only: document identity 8.1 (steps 5 and 6: the mark, what each word means, that it is no verdict), 8.7 (one sentence on
   the two cases) and section 14 (row "Locate door in fgOS"); write door 6.4 step 3; section 5 of `how-a-document-is-written.md` (one bullet). Run
   `fgos doc check` over the changed paths. Add the changelog fragment, first line `- Added: ...`.
8. **Measure again** as in step 1, same machine, same sitting, with the branch-point build run once more beside it. Write both medians into the report.

## Verification

Tests: `cargo test -p fgos-documentation`, `cargo test -p fgos --test all knowledge_verbs`, `cargo test -p fgos --test all doc_locate`,
`node --test test/skills/fgos-coding-knowledge.test.mjs`, then `fgos coding test run --base <branch point>` and
`fgos coding authority check --diff <branch point>`.

Text, run from the worktree root as one script; it exits 0 only when every check holds:

```bash
set -e
for f in \
  core/skills/_shared/doc-writer-door.md \
  domains/coding/skills/fgos-coding-knowledge/SKILL.md \
  domains/coding/task-specs/compound-learn.md \
  .agents/skills/_shared/doc-writer-door.md \
  .agents/skills/fgos-coding-knowledge/SKILL.md \
  plugins/fgOS/skills/_shared/doc-writer-door.md \
  plugins/fgOS/skills/fgos-coding-knowledge/SKILL.md
do
  grep -qF 'outside the registry: plan:<dir> |' "$f" || { echo "no report line: $f"; exit 1; }
done
if grep -qF 'A claim without a complete slip is not finished.' domains/coding/skills/fgos-coding-knowledge/SKILL.md; then exit 1; fi
if grep -qF '(or a drafted paragraph) and a complete slip.' domains/coding/task-specs/compound-learn.md; then exit 1; fi
if grep -qF 'non-engine decision' core/skills/_shared/doc-writer-door.md; then exit 1; fi
```

Pass: all green, `git diff --stat <branch point> -- packages/documentation/contracts` is empty, and the reviewer has read the three texts side by side and found the
same three cases in each.

## Rollback

Revert the phase's commits; nothing outside the branch changed.
