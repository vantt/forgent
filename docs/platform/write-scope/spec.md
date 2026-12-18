# Write-scope Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority for what a declared path scope means and whether two scopes can touch the same path, for one scope and for a whole set of them
Design status: Settled by the owner in the discussion of plans/261119-0030-resource-referee-graph-write-scope-stack (decisions 1-6, 17, 19, 22); the numeric limits were measured in phase 1
Implementation: Partial. The grammar, the matcher and the pairwise literal-prefix test exist as the crate fgos-write-scope under packages/write-scope (the move from packages/git/write-scope landed in plan phase 2); the set-level function `colliding_pairs` and the whole-scope `scopes_overlap` landed in plan phase 3
Canonical: Yes for the scope below, from the day the plan lands
Owner: Write-scope component (proposed)
Source: packages/write-scope (crate fgos-write-scope; moved there from packages/git/write-scope in plan phase 2, name unchanged)
Contracts: none of its own file; the numeric limits of section 8 are constants of the crate (`MAX_ENTRY_BYTES`, `MAX_ENTRIES_PER_ITEM`, `MAX_PAIRS`, `MAX_COMPARISONS`), owned by the Rust tests in `packages/write-scope/src/lib.rs`
Provenance: plans/261119-0030-resource-referee-graph-write-scope-stack/plan.md and reports/facts.md at base 40949614f077844005a986ca1f0f75c0c5e8f508 (2026-11-19)
Writer type: Agent draft writer
Canonical for: The scope-entry grammar, what a scope covers, the one may-overlap meaning, the lexical caveat, the set-level colliding-pairs function, the error policy for an entry that cannot be read and for an empty scope, and the limits of the set-level function
Use this when: Changing how a declared write scope is read or compared, or adding a caller that asks whether two scopes collide
Do not use this for: Granting paths to a run (Execution), enforcing a grant at commit (Git), the order of work (graph), or a verdict about a set of units (resource-referee)
Last reviewed: 2026-11-19
Related:
- plans/261119-0030-resource-referee-graph-write-scope-stack/plan.md
- plans/261119-0030-resource-referee-graph-write-scope-stack/reports/facts.md
- docs/platform/git/spec.md (section 6, RUL84)
- docs/platform/graph/spec.md
- docs/platform/resource-referee/spec.md
- docs/platform/component-boundary.md
```

## 1. Purpose and owned decisions

A run declares the paths it may write: a list of entries such as `docs/platform`, `src/**/*.mjs` or
`packages/git/rust/src/lib.rs`. Several places ask a question about those lists, and until now each
answered it with its own code. This component owns the answer.

It owns exactly these decisions:

1. **Grammar.** Which spellings of an entry are legal, and the one canonical spelling (section 3).
2. **Coverage.** Whether a given path lies in a scope (section 4).
3. **May-overlap.** Whether two scopes can touch the same path, with a stated soundness contract (section 5).
4. **Colliding pairs.** Given a set of items that each carry a scope, which pairs may touch the same path (section 6).
5. **Error policy.** What happens to an entry that cannot be read and to an empty scope (section 7).

It owns no policy. It does not know what a run, a plan phase, a Work item or a worktree is, and it never
decides whether a collision is acceptable; that belongs to the caller and, for verdicts, to
`resource-referee`.

## 2. Shared entities

| Entity | Meaning | Where defined |
|---|---|---|
| Entry | One string a person or tool wrote to name a path or a family of paths | section 3 |
| Canonical entry | The one spelling of an entry that every comparison uses | section 3 |
| Scope | A list of entries | section 4 |
| Item | `{ id, scopes }`: an id the caller chose and `scopes`, one flat list of entry strings | section 6 |
| Collision | An unordered pair of items whose scopes may touch the same path, with the entries of the first item that caused it | section 6 |
| Problem | An item-level report: one entry that does not canonicalize, one empty scope, one item beyond a per-item limit | section 7 |

## 3. Grammar

An entry is canonicalized by `canonicalize` (`packages/write-scope/src/lib.rs`). The rules, all taken from the code
that runs today:

- Leading and trailing whitespace is removed, using the ECMAScript whitespace set (it includes U+FEFF and
  U+3000 and excludes U+0085), repeated until the result is a fixed point (`docs /` becomes `docs`).
- Empty segments and `.` segments are dropped; `./docs`, `docs/` and `docs//` are one entry.
- Consecutive `**` segments collapse to one.
- Refused, by naming the entry: an absolute path (leading `/`), a backslash or NUL byte, an entry with
  nothing left after cleaning (`""`, `.`), a `..` segment, a first segment starting with `:` (git pathspec
  magic), and `**` that is not a whole segment (`ab**`).
- `*` inside one segment and `**` as a whole segment are the only glob characters. Every other character,
  `[ ] { } ! ? ( )` included, is literal.
- Duplicates are removed by `canonicalize_all`, keeping first-seen order.

The grammar is lexical: it reads the bytes of the entry and nothing else (section 5.2).

## 4. Coverage

`matches(path, scope)` answers whether a repo-relative path lies in a scope. A plain entry covers the path
itself and everything beneath it, by whole segments (`lib` covers `lib/a` and not `lib-old/a`). An entry
containing a glob must match the whole path. A queried path that is absolute, escapes with `..`, or carries
a backslash or NUL never matches, and nothing under `.fgos` ever matches, not even `**`. Query bytes are
never trimmed, and a byte path that is not UTF-8 is refused with a lossless hex diagnostic.

This is what Git enforces at commit and what dispatch enforces at run time. It is unchanged by this plan.

## 5. May-overlap

### 5.1 The meaning

Two entries **may overlap** when the literal leading segments of one lie inside, or equal, the literal
leading segments of the other. The literal leading segments of an entry are the segments before the first
one that contains `*`; an entry that starts with a glob segment has an empty prefix, which overlaps
everything. Two scopes may overlap when any entry of one may overlap any entry of the other. Concretely:

| a | b | may overlap | why |
|---|---|---|---|
| `lib` | `lib/a.mjs` | yes | `lib/a.mjs` lies inside `lib` |
| `lib/fo*` | `lib/foo.mjs` | yes | prefix of the first is `lib`, which holds `lib/foo.mjs` |
| `lib/a/**` | `lib/b/**` | no | prefixes `lib/a` and `lib/b` are disjoint |
| `docs` | `docs-old/x` | no | whole segments only |
| `lib/a*` | `lib/b*` | yes | both prefixes are `lib`; the rule does not look inside a segment |
| `**` | anything | yes | empty prefix |

This is the rule `fgos_write_scope::overlaps` applies to the prefixes of two entries
(`packages/write-scope/src/lib.rs:149`) and `scopes_overlap` applies to two scopes. It is the meaning dispatch admission already uses
(`src/workflow/case-admission.mjs:171` (retired; last at `3fda0e6433`)). It is chosen because it is the only one of the meanings found in
the repository (section 5.3) that is both sound and cheap enough to hold on a set.

### 5.2 The soundness contract

**May-overlap is sound over lexical paths: it never answers "disjoint" when the same spelling rules say one
file is covered by both entries.** Proof sketch: a path covered by a plain entry lies beneath it, and a path
covered by a glob entry starts with its literal leading segments, so every path covered by an entry starts
with that entry's prefix. A path covered by both entries starts with both prefixes, and two prefixes of one
path are always equal or one inside the other. The converse does not hold: the rule is conservative, so
`lib/a*` and `lib/b*` may-overlap although no file matches both. A refusal built on it says so, and a caller
that must run beside another narrows its entries.

The word *lexical* is part of the contract. These are **outside** it, and every verdict that rests on
may-overlap carries this caveat:

- **Case folding.** `lib/x` and `LIB/x` are different entries here; on a case-insensitive file system they
  name one file.
- **Unicode normalisation.** Two spellings of one name (precomposed and decomposed) are different entries.
- **Symlinks.** A path that goes through a symlink inside the repository is compared as written.
- **`.fgos`.** Coverage never matches `.fgos`, but may-overlap compares prefixes and so can report an
  overlap on it; this errs toward "overlap".

A claim of "disjoint" therefore means "disjoint as spelled". Nothing in this component reads the file
system.

### 5.3 The meanings found today, and the choice

Five different meanings of "do these two paths collide" live in seven code sites in the repository. They were
run on one set of pairs (`reports/facts.md`, section 3). One is chosen; the rest are replaced in the door plan
or recorded as debt.

| # | Meaning | Where | What it does | Fate |
|---|---|---|---|---|
| 1 | Equal strings only | `footprintOverlapAmong`, `src/state/graph-metrics.mjs:599` (deleted in c59e306753) | `lib` and `lib/a.mjs` do not collide; globs compared as strings. Not sound | Replaced by the chosen meaning in the Work adapter (door plan) |
| 2 | Containment, character cut | `overlaps` in the Node plan contract check (deleted by plan `261217-2109-plan-contract-node-check-retired`); `overlaps`, `packages/supervision/rust/src/portfolio.rs:200` | Cuts the entry at the first `*` character, not at a segment, and does not canonicalize: `lib/fo*` becomes `lib/fo`, which does not contain `lib/foo.mjs`; `./src` is not `lib`. Not sound. Both readers also delete every `*` before the rule sees it (`portfolio.rs:318`, and the Node check) | Replaced (door plan) |
| 3 | Containment, segment cut | `fgos_write_scope::overlaps`; `scopes_overlap` | The chosen meaning | **Chosen** |
| 4 | Regex glob | `pathsOverlap`, the retired Node plan lint (deleted; `fgos plan-lint` answers natively now) | Tests one entry as a regex against the other's text: `lib/a*` and `lib/*b` come out disjoint although `lib/ab` matches both. Not sound | Replaced (door plan) |
| 5 | Glob intersection | `globs_meet`, `packages/write-scope/src/lib.rs` | Segment-wise intersection of two patterns, used by propose and classify. Answers a different question (can two patterns name a file, plain entries as exact paths, not subtrees) | Not recorded debt: the door's yaml has `debt: []`; its `globsMeet` callers are consumers of this rule, listed in `allowed`, not a second definition |

The sites are: the Rust crate (meaning 3; its JS port is deleted), the plan-check script and the
supervisor reader (meaning 2, two sites), `footprintOverlapAmong` (1), `pathsOverlap` (4) and `globsMeet` (5).

## 6. Colliding pairs

The set-level function answers "which pairs of items may touch the same path" in one call.

Input: a list of items `{ id, scopes }`, where `scopes` is one flat list of entry strings (no nesting; the pair
test is per entry). Items are compared in input order.

Output:

```text
{ pairs:     [ { a, b, shared } ],
  problems:  [ { item, code, entry?, why? } ],
  truncated: null | { reason, limit } }
```

- A pair is reported once, with `a` before `b` in input order. `shared` lists the entries of `a`, in `a`'s
  own spelling and declaration order, each once, that may overlap at least one entry of `b`. The spelling is
  as declared, not canonical, because it is what a person resolving the collision typed.
- Pairs are ordered by the input position of `a`, then of `b`. The same input gives the same bytes.
- The function is a pairwise comparison of canonicalized entries. It builds no index and measures no
  threshold; if one timing recorded at the door plan's landing shows it is too slow, an index becomes a
  separate item (plan decision 19). It is proven against a naive pairwise oracle in Rust.
- A JavaScript copy of this function does not exist and none is added; the single-scope JS port is deleted too
  (section 9).

## 7. Error policy

An item never silently drops out of the comparison, because "I could not read it" must not look like "it
collides with nothing" (plan decision 17).

| Situation | Result | Code |
|---|---|---|
| An entry does not canonicalize (`.`, `..`, absolute, backslash, empty, `ab**`) | The item is reported in `problems` with the entry as written and the reason. The item's other entries are still compared | `entry-invalid` |
| An item has no entries at all (an empty or missing footprint) | Reported in `problems`; the item is not compared and is **not** claimed disjoint | `scope-empty` |
| An entry longer than the entry limit, or an item with more entries than the per-item limit | Reported in `problems` (an item-level finding); the rest of the set is still evaluated; the offending entry or surplus is not compared | `entry-too-long`, `scope-too-large` |

An invalid entry is reported by item and entry and never dropped. Callers decide what a problem means. The planner door refuses (plan decision 17); the plan check refuses; the supervisor marks that one plan
not admissible; `resource-referee`, when given such a problem as a fact, emits the blocking finding `footprint-entry-invalid` for it. The Work adapters differ on purpose,
by a named exception (plan decision 17): an entry that does not canonicalize makes that one item conflict
with everything, but a missing or empty footprint keeps meaning "no claim" in Work, because Work footprints
are optional and an item without one has never conflicted. That exception is recorded in the door plan and
is the only departure from this section.

## 8. Limits and truncation

The colliding-pairs function is the only function of the three new packages that may return a partial
answer. It stops at a cap and says so; it never returns a partial answer without `truncated`.

| Limit | Value | Basis |
|---|---|---|
| Entry length | 1024 bytes | longest footprint entry in any plan table or frontmatter today: 95 bytes |
| Entries per item | 512 | longest footprint today: 95 entries in one frontmatter, 35 in one table cell |
| Emitted pairs | 100000 | the number of items allowed in a graph (20000) makes more than a few thousand pairs a sign of one hot path |
| Pair comparisons | 50000000 | one comparison is one entry against one entry |
| Input bytes | 4 MiB per file the caller reads | largest `plan.md` today 128519 bytes; largest phase file 87072 bytes |

The values come from `reports/facts.md`, section 4. When the pairs cap or the comparison cap is reached the
function returns the pairs it already has, in the deterministic order above, with
`truncated: { reason: "pairs-cap" | "comparison-cap", limit: <number> }`. A caller that does not use the
referee must refuse to treat the answer as complete: the plan check errors and a Work adapter throws a named
error. The referee takes `truncated` as a fact and emits the blocking `facts-truncated` finding
(resource-referee spec, section 5). Per-item breaches are problems (section 7), not truncation.

## 9. Boundaries

**Why the crate leaves `git/`.** `fgos-write-scope` sat under `packages/git/` until plan phase 2 moved it (landed); three components use it:
Git (`packages/git/rust/src/land.rs:286`, `scoped_commit.rs`), the Node addon
(`packages/execution/node-addon/src/git/write_scope.rs`) and the land door
(`packages/land/rust/src/land.rs`, the overlap checks of a branch's footprint and of the base-overlap refusal; it sat in
`packages/supervision/rust/src/land.rs` until plan `261215-1220-land-trunk-transaction-only`). It has had no spec of its own and no row in (The legacy supervision land files were removed in `ed522e57c1`.)
`component-boundary.md`. The git spec already asked for a leaf: RUL84 (one write-scope matcher) says the lowest shared write-scope
leaf owns grammar, matcher and expansion, "may initially be a leaf module of the Git package but imports no
operations or consumer" (`docs/platform/git/spec.md`, section 6). This plan keeps that rule and takes the
step the sentence anticipated: its own directory and its own spec. The crate name `fgos-write-scope` and its
dependency-free status do not change.

**What stays elsewhere.** Execution owns which paths a run is granted; Git enforces a grant at commit. This
component only reads and compares spellings.

**No JS port.** The Node copy of the single-scope functions is deleted; Node callers reach the rule through the
addon's `writeScope` namespace. The cases of its golden suite now live in the crate's Rust tests
(`packages/write-scope/src/lib.rs`), the one owner of the rule.

**Guard against a new copy.** The door plan adds a `door` entry to `packages/component-authority/model/` whose
patterns match only definitions of the rule (`export function pathsOverlap`, `footprintOverlapAmong`,
`fn overlaps(` in `.rs` files under `packages/`); the row carries no debt.

## 10. Non-goals

- A change to coverage (`matches`), the grammar, or `expand` (generated-path widening).
- A trie, a measurement gate, or a JavaScript colliding-pairs function.
- Reading the file system, resolving symlinks, or folding case or Unicode.
- A policy about which collisions are acceptable.
- Replacing `globsMeet` or the path-matching copies in `src/runner/merge.mjs:163` (deleted in 4b667b497c) and
  `src/runner/frozen-judge.mjs:52` (deleted before 468c61e7a6); both are recorded follow-ups.

## 11. Lịch sử quyết định

| Id | Decision | Where it lands here |
|---|---|---|
| plan decision 1 | `packages/write-scope` leaves `packages/git/` | section 9 |
| plan decision 2 | Claims to colliding pairs is a set-level function of this component, not a layer of its own | section 6 |
| plan decision 6 | Dispatch kept its JS `write-scope.mjs` pinned to the Rust rule until dispatch moved; superseded 2026-11-25: `src/runner/dispatch/write-scope.mjs` (last at `74b608ad8`), `test/runner/write-scope.test.mjs` (`cb0469244`) and `test/git/write-scope-parity.test.mjs` (`9e166f430`) are deleted, their cases moved into the crate's Rust tests | section 9 |
| plan decision 7 | Only this function can truncate; per-item limits are item-level findings | sections 7, 8 |
| plan decision 15 | No new external crate; result types stay plain | section 6 |
| plan decision 17 | An entry that does not canonicalize, and an empty scope, are reported, never dropped | section 7 |
| plan decision 19 | Deterministic pairwise comparison, no trie, no measurement gate | section 6 |
| plan decision 22 | The contract is lexical: case folding, Unicode normalisation and symlinks are outside it | section 5.2 |
| phase 1 | The meaning is containment by literal leading segments; the numeric limits above were fixed from measured maxima | sections 5.1, 8 |
| phase 3 | `colliding_pairs` is a pairwise comparison over canonical prefixes, proven against a naive oracle in Rust; entries are deduplicated by canonical form keeping the first declared spelling; an item with no entries is `scope-empty` and skipped, an item whose entries are all unreadable is reported and compares nothing; the caps cut exactly at the limit (reaching it without exceeding it is not truncation). The addon exposes whole-scope `overlaps` and `collidingPairs`; `writeScopesOverlap` joins the one golden suite, run by Node and through the addon | sections 6, 7, 8, 9 |
