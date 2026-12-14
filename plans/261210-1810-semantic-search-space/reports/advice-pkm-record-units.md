# Advice: "record notes" in pkm, or extend units and spans

Date: 2026-12-14. One independent advisor (in-process agent; the planner head has no `run` grant, so no rfc panel ran)
read pkm v0.8.0 (tag `v0.8.0`, commit 0ef07f6) and compared it with similar tools. The planner re-read the cited lines
marked "checked" below. Owner chose direction A (extend units and spans) on the same day.

## Question

Should pkm gain "record notes": a profile key that declares a data file to be a list, with each entry as its own
note? Or does that just move a fgOS workaround into pkm?

## Verdict

It is not a hack in intent, but it has the wrong shape. pkm already has the matching concepts: units below a note,
spans, and search by granularity. Extend those instead of adding a new note kind in the profile.

## Evidence in pkm

- A note is bound to its file, and its id is the path including the extension. Data files are read as one note, with
  a single root span over the whole file. A root that is not a map becomes R0. (`docs/DECISIONS.md` section "Note từ
  file YAML và JSON", checked.)
- Units below a note already exist. They are declared on the type in the pack, compiled once per build, and a change
  to them rebuilds through `meta.codes`. (`docs/DECISIONS.md` section "Đơn vị dưới note và mã trần tách lúc đọc
  note", checked; `crates/pkm-core/src/schema.rs` `UnitRule`, `UnitKind`, checked.)
- Search by granularity `leaf`/`unit`/`section`/`note` is designed (`docs/spans.md` §6, checked) but not built. The
  vector branch keeps the best chunk per note and ranks by note. (`crates/pkm-search/src/query/branches.rs`, checked.)
- The id proposed by A, `components.yaml#<id>`, is the fragment-link syntax that pkm already resolves to a span. The
  syntax itself says the thing is a span, not a note.

## Comparable tools

- Splitting a data file into many entries: Astro `file()` loader
  (https://docs.astro.build/en/reference/content-loader-reference/) and Hugo content adapters
  (https://gohugo.io/content-management/content-adapters/). The advisor checked both.
- Static site generators split a file into pages because each entry is published as a page. PKM tools keep "note =
  file" and address smaller parts through block or heading ids (Obsidian, Logseq, Dendron). This comparison is the
  advisor's own reading and was not re-checked.

## Invariants A would touch, and the unit shape keeps

| Invariant | Direction A (record notes) | Unit shape |
|---|---|---|
| Note id = file path | broken | kept |
| Meaning of the link fragment `#` | gains a second meaning | still resolves to a span |
| Keeper and watcher, which run per file | need a table mapping one file to many notes | units are recomputed per note |
| Rule signature | needs a new component | covered by `meta.codes` |
| Data files are read-only | implies editable record notes later | still read-only |
| R0 for a root list | must be relaxed | must be relaxed |
| Chunking across entries | needs a span per entry | needs a span per entry |

## What would make it a hack

- A new profile key that duplicates `vault.types` and `units`.
- A note id that carries `#`.
- Ranking that only data files get.
- A one-file-to-many-notes table kept beside the keeper.

## Minimal non-hack shape

What was sent to pkm is in `pkm-request-record-units.md`:

1. A span per list entry.
2. `units` declared on the type, with each list entry as a unit.
3. Search at granularity `unit`.
