# Phase 5: A session write that cannot publish leaves no modified file behind

Capability: `code:implement`. Row: `p-j4tqea7c6h` (part 2).

## Facts

`write_and_publish` (`packages/run-supervisor/rust/src/head_request.rs:944-1090`) restores the file only for
`merge-slot-busy` (:1078-1086, `PUBLISH_BUSY` :1156) or for a new file refused before commit (:1074,
`REFUSED_BEFORE_COMMIT` :1152). A `resource-recovery-required` refusal on an existing file leaves it modified in the
main checkout (2026-12-04, `write-not-published`). `publish_edit` (`apps/fgos/src/wiring/session_write_publish.rs:69-127`)
restores on any refusal: the pattern to reuse.

## Steps

1. On every publish refusal, restore the file to its pre-write bytes (or remove a file the write created), and answer
   with the refusal code and the one verb to run; one restore path for all codes.
2. Tests in `packages/run-supervisor/rust/tests/head_request.rs` next to the busy-restore cases (:4633, :4668): a
   `resource-recovery-required` refusal on an existing file leaves it byte-identical.

## Verify

`cargo test -p fgos-run-supervisor --test head_request` passes.
