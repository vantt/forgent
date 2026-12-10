# Phase 8: review fixes (unit 7 brief)

Two reviews ran on `git diff origin/main...HEAD` of branch `domain-agnostic-item-component/p08` with
`phase-08-backlog-door.md` as the spec. The lead checked the blocking findings against the code. Every item below is
accepted unless it says otherwise. Fix each one, append a "Unit 7" section to
`plans/261125-2137-domain-agnostic-item-component/reports/phase-08-backlog-door.md` saying what you did per item
(number, what changed, test), and run the tests listed at the end.

## Blocking

A1. **Positional sequence.** `apps/fgos/src/wiring/backlog_host.rs` `StoreItemLog::events` numbers envelopes by their
index in `envelopes()`. The Event Store orders events across machines by `(ts, origin, …)`, so a fetched remote event can
land before events already folded. `View::apply` then skips it (it is at or below the cached sequence) and applies the
old last event twice. Base versions are positions too, so they move. Fix: never use a position as identity. Either fold
the whole stream on every read, as the question store does (`apps/fgos/src/wiring/questions.rs`, `receipt_fold`), or
key the cache on the store's own cursor (`docs/platform/event-store/spec.md`, readers and cursors, section 13). Base
versions must then be a stable value, such as the count of events on the target in deterministic store order, or the
last event's key, so that every machine folding the same events computes the same versions. Add a test with an
`ItemLog` whose order can insert an event before already-read ones; the view must equal a fresh fold.

A2. **Checks outside the critical section.** The base and idempotency checks in `Door::envelope`
(`apps/fgos/src/wiring/backlog_door.rs`) run against a view read outside any lock, and `View::apply`
(`packages/work-item/rust/src/model/view.rs`) does not check them again at fold time. Two sessions with the same `--base`
or `--key` both succeed. Fix both layers:
- the fold drops an event whose base version is not the target's version at that point, or whose key the target already
  recorded, so every machine converges on one winner;
- on one machine, read, check and append run under the consumer's gate (see how the questions wiring and the event-store
  spec section 13 take the Work gate; reuse that lock door and build no new one).

Test: two writers with the same base, where the first wins and the second is refused `stale-base-version` or dropped by the
fold.

A3. **`cargo fmt --check` fails** (CI `.github/workflows/ci.yml:443`) on `apps/fgos/src/wiring/portfolio.rs`,
`apps/fgos/tests/portfolio_check.rs`, `backlog_host.rs` and `backlog_door.rs`. Run `cargo fmt` on every touched Rust file
last.

## Should-fix

B1. `packages/supervision/rust/src/pending.rs` `clear` brings back superseded entries: after A1 and then A2 for one path,
`clear([A2])` leaves A1. Clear every entry of that path whose name sorts at or before the settled one.

B2. `pending.rs` copies the widen store (name minting, `install_once`, listing, the read-and-warn loop). Share generic
helpers parameterised by subdirectory and entry type, and keep one copy.

B3. `Door::add` appends the event before recording the pending file, so a failed pending write leaves an item with no
file. Record the pending file first and clear it if the append fails. Refuse an id the view already holds.

B4. A multi-event `set` that fails after part 0 cannot be retried: the same `--key` is refused on part 0. Make a retry
skip the parts already recorded (by `key#part`), or append the parts as one batch if the store has a batch append.

B5. `set --layer-c X --not-before Y` without `--status` drops `--not-before` and `--waiting-on` (the `else if` chain at
`backlog_door.rs:~335`). Apply every flag given.

B6. The near-duplicate search in `add_backlog_row` (`portfolio.rs:~1736-1771`) cannot see pending rows, and the row file
is written into the tree and then taken back (a crash leaves an untracked file). Search the pending rows too, and pass the
bytes in, never through a temporary file in `plans/backlog/`.

B7. `read_backlog_item` (`portfolio.rs:~309`) now accepts duplicate keys, junk lines and broken values that
`fgos_yaml_doc::parse(…, Profile::Tool)` refused. Keep that strict parse as the validity check, read the fields from the
crate, and add a duplicate-`status` test that is refused.

B8. `show` and `query` call `resolve_caller()`, which refuses a non-head shell, although `backlog.read` is declared Read
and Safe. Resolve the caller only for write verbs.

B9. `generate_backlog_index` keyed by id silently drops a duplicate id, and the survivor depends on directory order.
Refuse a duplicate id there.

## Nits (accepted)

C1. Write the view cache through `fgos_durable_file` (`replace_file`), as questions does; delete the hand-rolled temp
file and rename.

C2. `show` matches pending files with `path.contains(id)`, and `claimed()` uses `address.ends_with(id)`. Match exactly:
the file's frontmatter id or its exact path, and the claim's item.

C3. An unknown `link` relation needs its own refusal code (for example `unknown-relation`), not `unknown-item`.

C4. The work-item renderer `expect`s on the frontmatter writer: return a `Result` and map it to `frontmatter-invalid`.

C5. The provider's `invoke` checks that the subcommand's operation matches its own descriptor.

C6. Leftovers: fix the comments that still name `backlog add` as a publisher caller (`session_write_publish.rs:55`,
`git_incidents.rs:~520`). Rename `BacklogAddProvider` and `BacklogAddRequest` to `BacklogProvider` and `BacklogRequest`.
Make `--reviewed` take a value always, or no value always, and say which in the registry text
(`src/cli/command-registry.mjs`), then regenerate with `node scripts/export-command-selectors.mjs`. The duplicate
`split_frontmatter` in `portfolio.rs`: use the crate's splitter.

C7. `two_machine_claims_end_with_one_holder` runs on an in-memory map, not two clones of a bare origin. Rename it to
say what it proves (`concurrent_claims_on_one_ref_end_with_one_holder`). The two-clone test comes with the git claim
adapter, which waits on the owner's answer to q-zgdzw5lgfm. `claim` stays unregistered.

## Tests to run

`cargo test -p fgos --test backlog_door --test backlog_add --test portfolio_check --test migrate_portfolio`,
`cargo test -p fgos-work-item`, `cargo test -p fgos-supervision --lib`, `cargo fmt --all -- --check`,
`node scripts/export-command-selectors.mjs --check`, and
`node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs`. Report each
command and its result. If one cannot run in your sandbox, say so; do not skip it silently.
