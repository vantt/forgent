# Phase 8 — `fgos coding verify` and evidence

> Re-plan 261217: as written.

Wave 2. Depends on phases 4 (changes, tree, status), 5 (settings), 6 (env scrub). One implementer.

## Context links
- Brainstorm "Phân chia trách nhiệm" (evidence = tree hash, base, checks passed) and "bin là phần cứng"
- Release check precedent for running declared argv without a shell: `packages/session-host/rust/src/release.rs`

## Requirements
1. `verify(root, base, checks, ports)`:
   1. `checks` empty → refusal `verify-checks-undeclared`.
   2. Resolve `HEAD`, `base`, merge base → else `verify-base-unresolvable`.
   3. `verify` called from inside a check (env marker `FGOS_CODING_VERIFY_DEPTH` set by step 5) → refusal
      `verify-nested` (red team R5: no recursion through a check).
   3b. `changes::status_clean(root)` non-empty → `verify-tree-dirty` naming up to 20 paths.
   4. <!-- Updated: Red Team 2026-12-15 --> (no `when` matching: red team R14 dropped it.)
   5. For each check in order: run `run` with every whole word `{base}` replaced by the merge-base sha; caller env plus
      `FGOS_CODING_VERIFY_DEPTH=1` (otherwise unchanged: a nested `fgos` from a check is a nested call), cwd root, stdin null, stdio inherited, own process
      group with signals forwarded as in phase 7; record `{name, argv, exit, seconds}`; first non-zero exit stops the
      rest (Q5). `base` goes through `resolve_commit_ref` (which passes `--end-of-options`), never a raw rev string.
   6. Re-check `HEAD` unchanged and `status_clean` empty → else `verify-tree-changed` (no evidence written).
   7. Write `Evidence` (`v:1, tree, head, base, mergeBase, checksDigest` = sha256 of the canonical JSON of the declared
      checks, `testsDigest` = sha256 of the effective `verify.tests`, `at, passed, checks`) to
      `<main>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest[0..12]>.json` with
      `fgos_durable_file::replace_durably` (red team R3: a run against another base or another policy never replaces
      this one; the same tree, base and policy replace their own record).
   8. Answer: text one line per check plus `verified <tree> (passed|failed)`; `--json` → `fgos.v1` envelope with the
      evidence. Exit 0 passed, 1 failed, `precondition` for refusals.
2. `VerifyPorts { spawn, now }` seam for tests; no env switch.
3. Not in scope (follow-ups, AC10): land comparing evidence with the landed tree; trunk verifier reading it.

## Owned files
- Create: `domains/coding/rust/src/verify.rs`, `domains/coding/rust/tests/verify.rs`

## Tests
- `a_clean_tree_runs_matching_checks_in_order_and_records_evidence_keyed_by_its_tree`
- `evidence_for_another_base_or_policy_never_replaces_an_earlier_record_of_the_same_tree`
- `the_first_failing_check_stops_the_rest_and_evidence_records_failed`
- `a_dirty_or_untracked_tree_is_refused_before_any_check_runs`
- `a_check_that_changes_the_tree_voids_the_evidence`
- `an_unresolvable_base_and_empty_checks_are_refused_by_code`
- `the_base_word_is_replaced_by_the_merge_base_sha`
- `verify_called_from_inside_a_check_is_refused`
- No permission row: `pack.yaml` declares none for `verify` or `test`, so a head's call runs in its own cage and is
  never forwarded to the supervisor (red team R21); a cage that cannot write evidence is a follow-up, never a forward row.

## Verify
```bash
cargo test -p fgos-coding --test verify
```

## Done when
- AC4 owned by these tests and green.
