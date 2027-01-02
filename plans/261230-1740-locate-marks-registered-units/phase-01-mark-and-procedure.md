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

1. **Baseline first.** Build the untouched branch point once (`cargo build -p fgos`) and keep that `fgos` binary beside the build directory for step 8. Do not measure through
   `npm run fgos:dev`: it builds on every call and writes under `.fgos/`.
2. **The rule.** In `resolve.rs` add `registered_unit(view, path) -> Option<&Doc>`: the one doc `resolve_doc_path` finds, when its `current_path` is `path`.
   `attest` takes its target from it and keeps every refusal text and the enforcement-off answer. In `tests/knowledge.rs`, one test over the
   recorded resolver cases names the expected ones: "exact currentPath" is a registered unit; the alias, the split topic (several docs), the superseded path and the
   unresolvable path are not.
3. **The mark.** In `port.rs` add `enum Registration { Registered, Unregistered, Unknown }` (kebab-case, `Unknown` the default) and the field `registration` on
   `Candidate` and `MentionAt`; the constructors in `space.rs` and `scan.rs` write `Unknown`. In `locate.rs` add
   `mark_registration(answer, registry: Result<&View, &str>)`: it marks every candidate and mention, judges each path once, and on `Err` leaves `Unknown` and
   adds the reason to `action` through `add_note`. Crate tests: current path, page outside the registry, alias, ambiguous path, unreadable registry; rank and
   order unchanged.
4. **The host.** In the `Locate` arm of `answer` in `doc_locate.rs`, read the registry on a scoped thread beside `answer_locate`, from the main checkout's root
   when the call stands in a linked worktree, then mark before the record is written, so its duration includes the read. An error or a panic of that thread is
   `Err(reason)`. `Registry::view` becomes `pub(super)`. `answer_locate` does not change. The unit tests in the same file cover the three words of the text form and
   `action` printed on a full answer. In `routing.rs`, the comment on `storeless` says that `doc locate` reads the registry without store admission. In
   `packages/host-runtime/contracts/command-manifest.json`, the help of `doc locate` names `registration`. `human` shows `[registered]`, `[not registered]` or
   `[registration unknown]` per candidate and prints `action` whenever there is one, not only on a partial answer.
5. **Wiring tests.** In `apps/fgos/tests/knowledge_verbs.rs`: one registry with enforcement on, holding a page with a current path and an alias whose file also
   exists, plus a committed page outside the registry. For each path compare the mark from `doc locate --draft <text> --exact <term> --json` (mentions need no index) with the answer
   of `knowledge attest`. A second test: a stream the fold refuses gives `unknown` and exit 0. In `apps/fgos/tests/doc_locate.rs`, the existing linked-worktree test
   also asserts `unregistered` on a candidate, since its registry is empty. The recorded vectors do not change. Stop the index worker a test starts, as `doc_locate.rs` does.
6. **The procedure.** Carry the three cases and the report line into the three sources, then run `npm run build:skills`:
   - `core/skills/_shared/doc-writer-door.md`: step 3 reads `registration` of the carrier; step 5 applies to `registered` and `unknown`; step 6 applies to
     `unregistered`, and its "record a non-engine decision" becomes the report line; step 10 names the line; "What this door cannot catch" no longer lists a carrier outside
     the registry;
   - `domains/coding/skills/fgos-coding-knowledge/SKILL.md`: the description, "Two roles", the hard rules on slips, the slip section (the field `registration` when
     `unknown`, and its closing sentence), writer steps 2 and 3; lead step 1 (a claim is sent back for "no slip and no report line", and the check of an `unknown`); lead step 3 (a
     claim with a report line is not a missing slip and leaves no friction);
   - `domains/coding/task-specs/compound-learn.md`: Output and Verify-template.
7. **The specs.** Edit existing sections only: document identity 8.1 (steps 5 and 6: the mark, what each word means, that it is no verdict), 8.7 (one sentence on
   the two cases) and section 14 (row "Locate door in fgOS"); write door 6.4 step 3; section 5 of `how-a-document-is-written.md` (one bullet). Run
   `fgos doc check` over the changed paths. Add the changelog fragment, first line `- Added: ...`.
8. **Measure.** From the worktree, with the index `ready` and after one warm-up call of each, run the branch-point binary and the new one in alternation, ten calls each:
   `<binary> doc locate --dir <main checkout> --draft "<one fixed draft>" --json`. Write the draft, the load, all numbers and both medians into this plan's `reports/`. Both are
   debug builds, so the difference is an upper estimate for a release.

## Verification

Tests: `cargo test -p fgos-documentation`, `cargo test -p fgos --test all knowledge_verbs`, `cargo test -p fgos --test all doc_locate`,
`cargo test -p fgos --bin fgos doc_locate`, `node --test test/rust-host/help-routes.test.mjs test/cli/fgos-manifest.test.mjs`,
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
for f in domains/coding/skills/fgos-coding-knowledge/SKILL.md domains/coding/task-specs/compound-learn.md; do
  text=$(tr -s '[:space:]' ' ' < "$f")
  for old in 'A claim without a complete slip is not finished.' '(or a drafted paragraph) and a complete slip.' \
    'has its evidence line and a complete slip' '(no slip at all,'
  do
    case "$text" in *"$old"*) echo "old demand in $f: $old"; exit 1 ;; esac
  done
done
if grep -qF 'non-engine decision' core/skills/_shared/doc-writer-door.md; then exit 1; fi
```

Pass: all green, `git diff --stat <branch point> -- packages/documentation/contracts` is empty, and the reviewer has read the three texts side by side and found the
same three cases in each.

## Rollback

Revert the phase's commits; nothing outside the branch changed.
