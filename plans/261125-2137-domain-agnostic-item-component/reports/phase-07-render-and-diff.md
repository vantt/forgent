# Phase 7 report: render and reverse-load diff

Status: done. Branch `domain-agnostic-item-component/p07` (commits `50661aecb8`, `9559c1889a`, `183aede78e`).

## What landed

`packages/work-item/rust/src/render/` contains:

- frontmatter parse and format as pure text functions;
- `render_item`, which returns the git blob sha it would write;
- `render_index`;
- `diff`;
- `classify`, which sorts each change into import, refuse with a reason code, or both-sides;
- `archive_moves`;
- `render_artifact`, which renders a plan's `status`/`lead`/`host`/`base` and the status cell of its phase table, and a
  discussion's `status`/`planner`/`host`.

Tests are in `packages/work-item/rust/tests/render/` (47, green). `cargo test -p fgos-work-item` is green. The round
trip covers every `plans/backlog/*.md`, `plans/*/plan.md` and `plans/discussions/*/DISCUSSION.md`.

## Review dispositions

Every accepted finding was fixed in `9559c1889a` and rechecked by the green suite plus a test that targets it.

- **Accepted (blocking):** `render_artifact` patched entries in reverse key order using byte offsets taken before
  any edit, which corrupted plans whose keys run `status, base, lead, host`. Replacements are now sorted by their
  offset in the file, last first. A test replaces values of different lengths in that order.
- **Accepted (blocking):** `render_item` dropped frontmatter keys it does not model. Four live backlog files carry the
  `planner:` and `host:` claim lines that `claim-planner` writes. Unmodeled entries are now kept in place byte for
  byte.
- **Accepted (blocking):** `classify` skipped the model's existing checks. It now takes the registry, maps a layer-b
  status to layer a before the transition check, and runs `check_link`, `check_classification` and `check_layer_c`.
  There is one refusal test per reason code.
- **Accepted:** scalar quoting and reading now match `fgos-yaml-doc`, including `.inf`, `.nan`, `NaN` and tabs.
- **Accepted:** the round trip no longer allows 10% of backlog files to change bytes. Every file must match except a
  named, explained list.
- **Accepted:** a phase-table status cell is rendered by replacing its leading status token only, so a trailing note
  such as `done (main …)` survives. Import reads the leading token.
- **Accepted:** when the view holds no claim, the stale `lead`/`planner`/`host`/`base` lines are removed.
- **Accepted:** the checks now refuse a dropped `title`, `priority` or `area`, a priority outside the vocabulary, and
  a mistyped `goalRank` or `active`.
- **Accepted:** the index reads priorities from `vocabulary()`. An item with no path is now an error, not a guessed
  link.
- **Accepted:** patching keeps a comment or blank line that follows an entry, and inserts with CRLF in CRLF files.
- **Land gate (architecture door row "write a YAML frontmatter fence"):** the first land was refused because
  `render_item` built a fence by hand. Fixed in `183aede78e`: new frontmatter is written through
  `fgos-yaml-doc` `write_frontmatter`, now a dependency of the crate. The trunk was merged in `a9fe1d8793`.
- **Note for phase 8:** the door wires these functions in place of
  `apps/fgos/src/wiring/portfolio.rs` `parse_backlog_item` / `format_backlog_item_by` / `generate_backlog_index`,
  which phase 7 leaves untouched.
