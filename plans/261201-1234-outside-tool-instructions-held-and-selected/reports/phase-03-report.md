# Phase 3 report: scan and cut outside text

Status: done, not committed. Date 2026-12-10.

## What changed

- `packages/distribution/rust/src/outside_text.rs` (new, pure: no write, no spawn). `scan(root, readers, tools,
  ancestors, port) -> Scan` with `units[]`, `unselectable[]`, `project_text[]`, `problems[]`; `strip(text,
  scanned_file_digest, spans)`; `file_digest`; `Readers`/`Tools` (parse + `builtin()` from the two contracts, via
  `include_str!`); `Port` (`kind` = lstat, `read`, `list`) with `FsPort`.
- `packages/distribution/rust/src/lib.rs`: `pub mod outside_text;`.
- `packages/distribution/rust/tests/outside_text.rs` (new): 21 tests from in-memory fixtures plus one real symlink on a temp dir.

## Callers evidence

No existing symbol changed (new module, one `pub mod` line). It has no caller until phase 4 (rg, GitNexus absent: weak).
Reused: `skill_stamp::cut_frontmatter` and the `skill-stamp.v1.json` stamps (for the fgOS generated-header test).

## Decisions and deviations to carry forward

1. **No `regex` dependency in this crate.** `volatileLines` are regexes; `Cargo.toml` is outside the footprint, so
   `line_matches` is a small matcher for the subset the rows use (`^ $ . [..] \d \s \w`, escapes, `+ * ?`). An
   unsupported pattern (group, alternation, `{n}`) is a `BadPattern` problem and removes nothing. If the owner
   prefers the `regex` crate (already pinned at 1.13.1 by work-item), it is a one-line `Cargo.toml` change plus
   deleting the matcher (about 110 lines).
2. **`scan` takes a `Port`** as 5th argument; `ancestors` is a struct (`folders` nearest first, `repository_root`,
   `home`, `codex_home`) because rows stop at the repository root (agy) or at `/` (claude), and `$CODEX_HOME` needs a value.
3. **Source carries three spans:** `span` (the unit's own bytes), `block` (what a cut removes: the whole marker block,
   shared by the units of one AgentKit block, or the whole file) and `duplicate_starts` (identical earlier start lines,
   removed with the block, not reported). `Source::cut_spans()` is what capture passes to `strip`; `strip` merges
   touching spans, leaves one blank line per merged span, returns `""` when the whole file is cut.
4. **`strip` error** is `StripError::{FileChanged, BadSpan}` (the plan named only `FileChanged`; a span past the text
   or inside a character must not panic).
5. **Held bytes** are the canonical form of the unit's inner text (marker lines excluded); the block is what is cut. The
   digest uses canonical form, volatile lines removed, then the adapter's rewrites; a block's own text before its first
   heading rides with the first unit.
6. **Unit names:** a block unit is named by its `:label` when present, else the marker name; a heading not in
   `headingUnits` and any name that is not a slug become `x-<12 hex>` with a `SluggedName` problem.
7. **Ancestor and global files** are listed in `unselectable` only when they hold outside text (a folder file always,
   a marker file only with a block); `clis` lists every CLI that reads that path (pi's one-of-per-folder rule is applied).
8. **Generated-header test** covers the skill wrapper stamps and the assembly header from `skill-stamp.v1.json`; the
   instruction-projection comment has no constant in Rust or in a contract and sits inside fgOS's `fgos:` block, which
   is excluded by name.

## Verify

- `cargo test -p fgos-distribution --test outside_text` (CARGO_TARGET_DIR in the scratch dir): 21 passed.
- `cargo clippy -p fgos-distribution --all-targets`: no warning from the new files (3 existing warnings elsewhere
  in the crate); `rustfmt` applied to the two new files.
- Not run: `cargo test --workspace` (phases 2 and 9 are editing in parallel).
