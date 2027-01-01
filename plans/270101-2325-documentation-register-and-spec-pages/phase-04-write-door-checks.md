# Phase 4: The write door: facts, questions and reasons

Capability: `code:implement`. Decisions: KD-D24, D26, D27, D28. Criteria 3, 5, 7.

## Inputs

- `packages/documentation/rust/src/writer_door/` (`changes.rs`, `commit.rs`, `ticket.rs`, `checks.rs`), `doc_checks/rules.rs` (`check_classified`).
- The crate module of phase 1. `doc-writer-door/spec.md` 6.2, 6.5, 6.6.
- `core/config-standard/docWriterDoor.yaml`, its schema, and `packages/config/rust/src/ladder.rs` with its fixtures.

## Files

The footprint of row 4. The help text of `fgos doc ticket` is in the manifest, which phase 3 owns: send it the wording.

## Steps

1. A page with the `page` key is judged by its kind (`page-facts`) in place of the 12-field header; every other platform page keeps today's rule. Both forms pass during the change-over.
2. A new Spec page needs a question, a question no other page has, and its name in the page above it in the same commit (`question-is-new`). The refusal names the key, the other page or the page above.
3. Read removals in `changes.rs`: a deleted document of the locate corpus; a heading gone from a Spec page (old or new form) or a View; a name gone
   from `components`, `documents`, `topics`, `basedOn` or `requirements`.
   A heading whose anchor still stands anywhere in the page is not gone. It counts as reworded only when most of its section's text stands under the new heading; pairing by level alone, as
   `new_headings` does, is not enough. In a merge, judge what both parents have and the result lacks.
4. Ticket: decision `remove`, and `gone` rows on any decision. `merged` and `moved` need a `to` that exists after the commit; `obsolete` needs `change` and `why`. One ticket may carry many rows.
5. Check `gone-with-reason`, in the first group of the commit moment: each removal needs a row. Exempt: a component that leaves one Area list and enters another in the same commit. A merge
   is judged by the rule above, unlike for the other ticket checks. A person's commit is recorded. The record keeps place, fate, `to`, `change` and the short `why`, never document text.
6. Net loss of `lostWords` or more in one page: a warning with the number.
7. The move rule: the old place needs a link only while something still points at it.
8. Replay over every commit on main since 2026-11-15 that removes a document or a heading under `docs/`, merges included (about 11 commits, 62 documents), by a script kept in the run's scratch folder.
   Write each refusal and each pass with "right" or "wrong" to `reports/gone-check-replay.md`. A wrong one means the rule is fixed and the replay run again.
9. The checks of pages with the `page` key, and of links into a page the commit moves or deletes, cover all of `docs/`, not `docs/platform` alone. Pages that cannot be read, or no time left, are
   recorded as not judged and never refuse.

## Verification

`cargo test -p fgos-documentation`, `cargo test -p fgos --test all doc_check`, `cargo test -p fgos --test all doc_ticket`, `cargo test -p fgos-config`, then `fgos coding test run --base <branch point>`.
Cases that must exist: two sections swapped; a section replaced by an unrelated one; a merge that drops a section. Pass also needs the replay with no wrong answer left.

## Rollback

Revert the phase commit. On a release: take `gone-with-reason` out of `docWriterDoor.moments.commit`.
