# Phase 3: Private detail store

Capability: `code:implement`. Wave 2. Depends on phase 1 (both write `friction.rs` and `friction-kinds.json`).
Serves the settled decision on private text: people's words, transcript excerpts and credentials in output never enter
a git-tracked file or an external service, for every producer.

Why it is still needed (refresh of 2026-12-18): this repository ignores `.fgos/observe/records/` since `bae4580199`
and redacts declared secrets and credential words in friction detail, but no code ignores that directory in another
project that uses fgOS, and redaction does not cover people's words. The store fixes both for every project.

## Inputs

- `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md`, section 3 row "Privacy of detail"
  and section 6 "Private detail".
- `packages/observe/rust/src/friction.rs`: `RecordInput.detail`, `stamped_detail`, `redact_detail`,
  `DETAIL_REDACTION_REV`, the record write, and `show`/`list`/`rank` (which print or skip `detail`).
- `packages/observe/rust/src/friction_cli.rs` (flags of `fgos friction record`, `--detail`, `--detail-stdin`).
- `packages/observe/rust/src/record/types/` (`DETAIL_MAX_BYTES`) and `packages/observe/rust/src/shard.rs` (the one
  shard door: real directories, no-follow open, one `write_all` under the lock) and `store_lock.rs` (the one lock).
- `packages/host-runtime/contracts/command-manifest.json` and `command-routes.json` (the `friction record` flag rows).
- `apps/fgos/src/routing.rs` `window_call` (a confined head's `--detail-stdin` becomes `--detail <text>` before the
  socket; a boolean flag passes through unchanged).

## Files it may write (footprint)

`packages/observe/rust/src/private_detail.rs` (new), `packages/observe/rust/src/friction.rs`,
`packages/observe/rust/src/friction_cli.rs`, `packages/observe/rust/src/lib.rs`,
`packages/observe/rust/friction-kinds.json`, `packages/host-runtime/contracts/command-manifest.json`,
`packages/host-runtime/contracts/command-routes.json`.

## Steps

1. **The store** (`private_detail.rs`, generic: it knows no producer by name):
   - `append(root, writer_id, record_id, text)` appends `{recordId, ts, text}` to
     `.fgos/observe/private/<writerId>.jsonl` through the shard door under the observe lock. Before the first write it
     creates the directory and `.fgos/observe/private/.gitignore` containing `*`, so the store is ignored in every
     project without touching the root `.gitignore`. Text is redacted with the same `redact_detail` and capped at
     `DETAIL_MAX_BYTES` on a character boundary.
   - `read(root, record_id)` returns the text, or `None`.
2. **Friction door.** A boolean `--private-detail` on `fgos friction record`: the detail given by `--detail` or
   `--detail-stdin` goes to the store, the record gets no `detail` and gains the attribute `fgos.friction.detail_ref`
   (the record id), declared in `friction-kinds.json` on `fgos.friction.recorded` and on phase 1's
   `fgos.friction.unsettled`. Without a detail it is refused (`friction-invalid-input:`).
   `fgos friction show` prints the private text when it can read it locally and `detailRef` otherwise; `list` and
   `rank` never print it. The write is fail-open like every friction write.
3. **Flag rows.** Add the flag to `command-manifest.json` and `command-routes.json`.
4. **Proofs**, inline in `private_detail.rs` (the lowest layer that observes them, and no `tests/all.rs` edit in a wave
   where phase 4 writes it):
   - recording with `--private-detail` and the detail "khoan, cái này là gì" leaves no byte of it in any file under
     `.fgos/observe/records/`, and `read` returns it;
   - in a temporary git repository, `git check-ignore .fgos/observe/private/<writer>.jsonl` exits 0;
   - a plain `--detail` record still stores its detail.
   Extend the existing friction record test in `friction.rs` only where it asserts the full attribute set.

## Verify

```bash
cargo test -p fgos-observe --lib private_detail
cargo test -p fgos-observe --lib friction
node --test test/scripts/rust-test-targets.test.mjs
```

Pass: every command exits 0.

## Rollback

`git revert` of this phase's commit. Store files already written stay on disk under their own ignore file, and no
record depends on them for anything but display.
