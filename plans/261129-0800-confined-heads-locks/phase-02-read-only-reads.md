# Phase 2: No state writes from read verbs

Serves D2 and acceptance criterion 3 (backlog p-mqflawmhp6, p-btxvtb34u3). Capability: `code:implement`.

## Inputs

- Discussion §6 shape item 3, rows R3 and R4.
- `packages/questions/rust/src/usecase.rs`: `refresh_view` is called by `list` and `show` (read verbs) as well as
  `finish_with` after writes.
- `apps/fgos/src/wiring/questions.rs` (cache dir `.fgos/cache`), `apps/fgos/src/wiring/questions_hook.rs` (reads the view).
- `packages/session-host/contracts/head-permissions.v1.json`: the rows marked `read: true` and the forwarded read
  verbs (`questions`, `session list`, `session read`, `supervisor queue`, `supervisor plans`, `slots`).
- `src/state/hot-lock.mjs` line with `.hot.tmp-` (the old `fgos answer` EROFS).
- `docs/platform/questions/spec.md`.

## Files it may write

packages/questions/rust/src/usecase.rs, packages/questions/rust/tests/**, apps/fgos/src/wiring/questions.rs,
apps/fgos/src/wiring/questions_hook.rs, apps/fgos/tests/questions_head.rs, docs/platform/questions/spec.md.
A fix outside these files that serves this phase's criterion goes through `fgos supervisor widen`.

## Steps

1. Reproduce: run `fgos questions` and `fgos questions show <id>` with `.fgos` read-only (a test fixture with the
   cache dir read-only) and confirm the `durable install failed ... Read-only file system` warning.
2. Make `list` and `show` read only: they render from the fold and never write the view. The view is written only
   by write verbs (`finish_with`).
3. Find which door must refresh the view when events arrive from another machine (`rg -n "VIEW_FILE|refresh_view|questions.json"`);
   if no write door covers that case, let the hook read the fold when the view is older than the stream, inside
   the questions crate. Say in the commit which one was chosen.
4. Run every read verb listed in Inputs against a read-only `.fgos` and record, per verb, "no write, no warning"
   or the write found. Fix each write found (widen first if outside the footprint).
5. `fgos answer` and the `.hot.tmp` write: confirm that from a head every `fgos` argv goes through the request
   socket (E3, E12), so the work store never writes inside the cage; record the evidence. No new grant.
6. Update the questions spec: read verbs never write the view.
7. Owning proof: extend `apps/fgos/tests/questions_head.rs` with the read-only `.fgos` case (no write, no warning).

## Verify

```bash
cargo test -p fgos-questions
cargo test -p fgos --test questions_head
```

Pass: green, and `reports/read-verbs-read-only.md` lists every read verb with its result.

## Rollback

Revert the phase's commit; the view is rebuilt by the next write verb.
