# Phase 4 — Changes and selection rules

> Re-plan 261217: as written; the git reads extend the pack's one git adapter (`src/authority/git.rs` `Checkout`: diff entries, status, merge base, tree, text at a commit) instead of a second paging loop.

Wave 1. Depends on Plan 2 landed. One implementer.

## Context links
- `scripts/lib/test-deps.mjs:167-225` (`selectAffected`), `:264-273` (`deferHeavy`), `:347-441` (collect changes,
  range changes, symlink exclusion), `:443-500` (`auditSelection`, `summarizeRuns`, `readJsonLines`)
- `packages/git/rust/src/inspect.rs` (`status` :348, `diff` :449, `resolve_commit_ref` :1194, `compare_commits` :1231,
  `read_objects` :777), `packages/git/rust/src/driver.rs:2204` (`main_checkout_root`)

## Requirements
1. `src/test/changes.rs` — contract items, through `fgos_git` only (no `git` subprocess):
   - `collect_changed(root, base)`: resolve `HEAD` and `base`, merge base; error text
     `invalid or unresolvable base "<base>"`; four sources (committed merge-base..HEAD, staged HEAD..index, unstaged
     index..worktree, untracked) with rename detection; a rename yields the old path (`status D`, `renamed_to`) and the
     new path (`renamed_from`); dedupe by (path, source); untracked bare `node_modules`/`target` entries dropped;
     git failure → `git read failed: <msg>`.
   - `collect_range(root, from, to)`: both halves of a rename, `source: range`; error
     `cannot read the changes from <from> to <to>: <first line>`.
   - `text_at_revision(root, rev)`: blob text or `None` when absent; error when unreadable (cap 32 MiB).
   - `tree_of(root, rev)` (tree oid of a commit) and `status_clean(root)` (dirty tracked + untracked non-ignored paths,
     same symlink exclusion) — used by phase 8.
2. `src/test/select.rs` — contract items with today's rules and **exact reason strings**:
   `not in the dependency map`, `the test file itself changed`, `imports a changed module`,
   `uses <dep>, which a Rust change rebuilds`, `reads <dep>, changed: <path>`. `rust:workspace` hits when any crate is
   reached; `rust_crates = None` means whole workspace (every `rust:` dep hits). `defer_heavy` keeps tests whose reason
   starts with `the test file itself changed` or `not in the dependency map`; `defer_over <= 0` defers nothing.
   `summarize_runs` and the quantile/rounding rules as Node (`fullReasons` path-normalised with `<path>`).

## Owned files
- Create: `domains/coding/rust/src/test/changes.rs`, `domains/coding/rust/src/test/select.rs` (unit tests inline),
  `domains/coding/rust/tests/test_changes_git.rs` (temp repo built through `git` CLI in the test only).

## Tests (rows B7-B9, B16, B19, B22, B25-summary)
- Unit `select::tests`: B7, B8, B9, B16, B22, `run_metrics_are_summarised`.
- Process `test_changes_git.rs`: B19 `changed_paths_come_from_four_sources_and_keep_both_rename_halves`, plus
  `an_unresolvable_base_is_an_error_not_an_empty_change` and `a_range_lists_both_halves_of_a_rename`.

## Verify
```bash
cargo test -p fgos-coding select:: changes::
cargo test -p fgos-coding --test test_changes_git
```

## Done when
- Rows B7-B9, B16, B19, B22 owned and green; reason strings equal the Node strings character for character.
