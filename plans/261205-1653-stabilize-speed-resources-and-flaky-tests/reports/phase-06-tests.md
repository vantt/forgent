# Phase 6 report: projections and mailbox tests

Status: projections test done by reading, not yet run. Mailbox cause named by reading; its fix is outside this write scope (see needsWrites). A seat has no host binary, so nothing that compiles rules or runs the mailbox ran here, and this report states no pass or fail counts.

## Projections test (p-2ti4sg4kph)

`test/setup/instruction-projections.test.mjs`, test "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy".

Proven by reading:
- `computeInstructionProjection` calls `compileRuleSet(projectRoot)` (`src/setup/instruction-projections.mjs:364`) before reading the compiled rule set (`:365`), so `computed.effectiveSetContent` and `computed.projectionContent` are a fresh render even where the tracked `.fgos` copy is skip-worktree and never changes.
- The test compares what `git show :<path>` returns (the index, which is what gets committed) with that render: the AGENTS.md managed block through `spliceManagedProjection` (same call the inspector uses, `:403`) and the compiled rule set byte for byte.
- A linked worktree is detected by `--git-dir` differing from `--git-common-dir`; in the main checkout the test skips and the existing "tracked instruction projections are current" test still judges the working tree.
- No env switch, flag or test-only branch was added; nothing was weakened. No edit was needed this round.

The lead must run (outside the seat, with a host):
1. In the worktree: `FGOS_HOST_BIN=<host> node --test test/setup/instruction-projections.test.mjs` — expected to pass.
2. Falsify: change one line inside the managed block of `AGENTS.md`, `git add AGENTS.md`, rerun the same command — the linked-worktree test must fail. Restore with `git checkout HEAD -- AGENTS.md` (and `git add AGENTS.md` if needed).
3. In the main checkout, same command: the linked-worktree test must report skipped, the rest pass.

## Mailbox flake (p-wwegrs5c6e)

Cause: a hook call that cannot take the mailbox lock within `mailbox.hook.lockWaitMs` (100 ms) gives up before it registers the head, and the call that would register it is the head's only one before it waits.

Evidence, in order of the call:
- `packages/mailbox/rust/store/src/hook/shell.rs:398` sets the wait to `hook.lock_wait_ms`; the shipped value is 100 (`packages/mailbox/contracts/limits.v1.json:28`).
- `shell.rs:408` `record.hold(...)`: registration happens inside this closure (`begin_with_roles`, `:409`), so a head with no binding is registered only if the lock is taken.
- `shell.rs:~417-421`: `Err` from the hold returns `record_unwritable` with `Quiet::Record(...)`. `record/mod.rs:277-281` maps an acquire timeout to `RecordError::LockBusy`. That call returns quiet and writes no binding; for a confined head `record_unwritable` (`shell.rs:258-286`) only tries to deliver mail through the supervisor's door and sets `registered: None`.
- The only retry is "the next hook call" (spec `docs/platform/agent-mailbox/spec.md:469`). In `test/scripts/mailbox-live-confined.test.mjs` (pair test, ~:391-440) each stub head makes exactly one hook call (step 1 `ls`) and then blocks on `go.txt`, which the test writes only after `waitFor` sees two bindings. So a head whose one call lost the lock is never registered, and `assert.ok(bindings, 'both heads registered')` gets null.
- The contenders are the two heads' own registering calls: each holds the lock for a write plus fsync (spec cites up to 135 ms p95 on ext4 under load, `limits.v1.json` line for `mailbox.verbs.lockWaitMs`), longer than the 100 ms the second call waits.
- `fed3427ece` raised `hook.lockWaitMs` to 5000 in the pair's config (`test/scripts/mailbox-live-confined.test.mjs:404`). That hides the cause by waiting longer in the test only; the hook in production still loses a first registration to a 100 ms skip.

Fix (outside scope): in `packages/mailbox/rust/store/src/hook/shell.rs`, when the hold returns `RecordError::LockBusy`, read the snapshot the way the unlocked no-work check does (`shell.rs:~335-350`); if this writer has no binding, take the lock for the registration with `input.hook.verbs.lock_wait_ms` (2000, the wait `send` and `inbox` already use for the same reason, spec `:575`) instead of skipping. A head that is already registered keeps the 100 ms skip. This is not a longer global wait: the 100 ms budget stays for every call that can safely skip, and only the call that loses a head's registration outwaits it. The owning proof is a Rust test beside `packages/mailbox/rust/store/tests/record_contention.rs:365` (a hold with a held lock for an unregistered head registers it; for a registered head it still skips). After that lands, remove `PAIR_CONFIG` and its comment from the pair test so the proof runs on the shipped config.

I did not edit the mailbox test: removing the 5000 ms config before the hook fix would make the flake return.

The lead must run (outside the seat, with a host and a working bwrap, after the hook fix lands):
1. `node --test test/scripts/mailbox-live-confined.test.mjs` — the pair test must run, not skip.
2. Under load, repeated: `for i in $(seq 1 20); do node --test --test-name-pattern="two heads in two sandboxes" test/scripts/mailbox-live-confined.test.mjs || break; done`, with the shipped 100 ms config (PAIR_CONFIG removed).
3. `cargo test -p fgos-mailbox-store --test record_contention` for the new hook-registration case.
