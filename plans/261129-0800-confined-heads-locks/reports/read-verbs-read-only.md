# Read verbs are read-only

## Review fixes: checkpointed receipt reads and view fallback

Assignment `unit-run-1795918293222-fc45facb/producer/1` completes the three requested review fixes only;
step 5 routing remains out of scope. No lifecycle verbs, staging or commits were run.

- The hook **folds the stream (the chosen door)** rather than relying on a write door to refresh the view.
  `questions::receipt_fold` reuses the existing `event_store_clone::open`, Event Store `read_checkpointed`, and
  questions crate `fold`; the previous hook's `HostLogOpener::reader` walked history from zero. The checkpoint is
  rebuildable, verified by the store, and stored under `<machine state>/cache/questions/<common-dir SHA-256>.json`,
  not in project state. Worktrees share their clone's checkpoint. Missing, invalid or unwritable checkpoints retain
  the Event Store's normal read semantics; an unwritable checkpoint is not a stream-read failure.
- Successful stream reads remain authoritative even when a stale view exists. Any stream-open/read failure,
  including topology/Git/floor failure or incomplete history, now uses the existing bounded 4 MiB view reader.
  It may be stale, intentionally preserving the former hook's ability to deliver cached answers inside a cage.
  Neither the view nor any other project file is refreshed. The hook may initialize machine Git state and write
  its machine checkpoint; the module doc and questions spec section 8 now say **no project state writes**.
- Extended the existing owning host proof
  `the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer`, rather than adding a competing proof.
  It now reads 2,002 real sealed events (1,000 historical asked/cancelled pairs plus the answered question), verifies
  the machine checkpoint contains them, and runs a fresh hook process with the view removed. Unchanged checkpoint
  bytes and inode show the second read continued the checkpoint without replacing it after a walk from zero.
  Corrupting the store identity then proves a stream-read failure still delivers the cached answer with exit 0,
  empty stderr and unchanged view. An invalid oversized fallback remains silent. Event Store checkpoint tests own
  cursor/ref validation; this is the hook wiring proof, not another implementation of those checks.
- **Measured timing:** the warm, fresh-process `UserPromptSubmit` hook took **252.951589 ms** against that 2,002-event,
  **1,458,815-byte checkpoint** fixture (debug build, this host), including process startup, store read, fold and
  notice generation. Command: `cargo test -p fgos --test questions_head the_receipt_hook -- --nocapture 2>&1 | tail -10`.
  This is below the hook's 10 s timeout. Checkpointing avoids repeatedly walking certified sealed Git history;
  parsing/folding retained envelopes still scales with their size, so this is not a claim of constant total cost.
- Required checks, all with `set -o pipefail` and capped output: `cargo test -p fgos-questions 2>&1 | tail -15` PASS;
  `cargo test -p fgos --test questions_head --test questions_hook --test questions_verb 2>&1 | tail -20` PASS
  (11 + 4 + 5 reported tests); `cargo test -p fgos --bin fgos wiring::questions_hook 2>&1 | tail -10` PASS (5 tests).
  `git diff --check` PASS. Existing bwrap limitations and third-party arraydeque compiler warnings below still apply.
  Full workspace/npm/release gates were not rerun for these bounded review fixes.
- Documentation locate was rerun against this existing report; the existing questions spec remains the owning surface.
  Impact-analysis remains degraded: dispatch reports GitNexus configured but missing (`tool.missing`). Manual review
  confirms only the early receipt-hook path uses the new fold adapter; verb list/show/write behavior is unchanged.
  MDView preview was attempted for both updated markdown files but refused with `attempt to write a readonly database`;
  no preview URL is available. No new config, dependency, permission grant or runtime incident class was added.
  No out-of-scope write is needed
  for these review fixes; historical widening requests below remain integration concerns, not this unit's requests.

## Reapplication verification

Assignment `unit-run-1795917119940-9b50eca7/producer/1` applied the supplied patch with plain `git apply`.
Both requested Cargo commands passed again with `pipefail` and capped output; the five hook unit tests and
`git diff --check` also passed. This reapplication unit is complete; step 5 remains outside its assignment.
The sections below preserve the earlier unit's investigation and verification record, including its historical
`needsWrites` and tooling failures; those are not new requests to widen this unit's scope.

## Result

The question-cache fix and both required Verify commands pass. Full phase completion is **blocked** on step 5:
the checkout does not route every head argv through the request socket. No out-of-scope file was edited, no grant
was added, and no commit or lifecycle transition was made.

## Diagnosis and implementation

- Before the fix, the new read-only fixture failed with:
  `fgos: warning: questions.json: durable install failed at temp-created (installed: none): Permission denied (os error 13)`.
  The captured failure was from `questions --json`; source showed the identical `refresh_view` call in `show`.
  This fixture uses directory mode 0555 and file mode 0444, not a read-only mount, so its error is EACCES, not EROFS.
- `Questions::list` and `Questions::show` now render the stream fold with `warning: None`; only write completion
  (`finish_with`, `packages/questions/rust/src/usecase.rs:243`) refreshes the view. Durable-write warning behavior remains.
- Prior art: `git log -S'refresh_view'` identifies `768506cd75` as the introduction. Extended that mechanism rather
  than adding a cache writer or a synchronization mechanism. The existing owning view test was updated, not duplicated:
  `writes_refresh_the_view_but_reads_fold_remote_events_without_writing` owns write refresh, remote-fold freshness,
  unusable-cache reads, and warnings after durable writes.
- Search of `VIEW_FILE`, `refresh_view`, and `questions.json` found no remote-sync write door maintaining this view.
  Chosen solution: the hook reads the existing questions crate's `fold` through `HostLogOpener::reader` in a repository.
  It always folds rather than guessing freshness from mtimes: the view has no causal watermark. A local answer,
  even one written after a sync, cannot certify a timestamp-based watermark for remote event contents.
- The hook does not repair or refresh the view. Outside a repository it retains the existing bounded view reader;
  disk-only `GitDriver::topology_at` avoids initializing Git machine state merely to discover there is no repository.
  The original silent-on-stream-failure choice is superseded by the review fix above: stream failures now use
  the bounded, possibly stale view fallback.
- Host wiring proof `the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer` runs the real hook
  against a real event stream with an obsolete open view, and again with no view. It gets the answer without
  changing/recreating the view. This simulates an out-of-date local projection, not a live two-machine sync.

## Read-verb matrix

Owning CLI proof: `apps/fgos/tests/questions_head.rs:279`,
`read_verbs_leave_read_only_state_unchanged_without_warnings`.
The fixture creates a real repository, project identity, question stream and head identity; it then makes the entire
project `.fgos` tree read-only. All calls use the real host; `session list` uses the real checkout Node payload via
an explicit dev manifest, not a stub. The proof compares every `.fgos` file and its bytes before and after the calls.

| Verb executed | Result with read-only `.fgos` |
|---|---|
| `questions --json` | exit 0; no write, no warning; stderr empty |
| `questions list --all --json` | exit 0; no write, no warning; stderr empty |
| `questions show <fixture-id> --json` | exit 0; no write, no warning; stderr empty |
| `session list --json` | exit 0; no write, no warning; stderr empty |
| `session read head:supervisor-bob --json` | no write, no warning; exit 1 with the asserted `session-has-no-pane` refusal: this fixture has no terminal pane |
| `supervisor queue --json` | exit 0; no write, no warning; stderr empty |
| `supervisor plans --json` | exit 0; no write, no warning; stderr empty |
| `slots --json` | exit 0; no write, no warning; stderr empty |

These cover both `read: true` rows (`questions`, `session list`) and the additional forwarded read verbs in the brief.
A successful live terminal read is not proven by the pane-less fixture. Existing real request-server tests still
prove queue/plans/slots socket wiring. The namespace-backed head test cannot execute here: `bwrap --ro-bind / / true`
refuses namespace creation. Its existing non-CI skip remains unchanged; the permission-mode read-only proof does run.
Snapshots concern project `.fgos`, not all machine state: the shared Git adapter may initialize machine-level
readiness/cache state on cold reads. This report does not certify zero writes anywhere on the host.

## Step 5: fixed, with test

`confined_head_call` (`apps/fgos/src/routing.rs`) now sends a head's plain Work `answer`, `session list` and
`questions show` through the head request socket as window frames, so the session-host permission table decides them
(the secretary has no `answer` row: ask/deny there, never run in the cage). No grant was added and
`head-permissions.v1.json` is untouched. A confined worker without a socket keeps its local route. Owning proofs:
routing unit test `a_confined_questions_list_is_one_window_frame_and_the_other_sub_commands_are_left_alone`, and the
host test `a_heads_plain_answer_session_list_and_questions_show_reach_the_request_socket_and_write_nothing_locally`
(`questions_head.rs`), which shows the three frames reaching the socket and `.fgos` byte-identical afterwards. The hook
description in `command-registry.mjs` and `command-manifest.json` now names the checkpoint read, the view fallback and
"no project state". The hook wiring proof moved to `questions_hook.rs` and also covers an answer that exists only as hot,
unsealed local events on a reused checkpoint (it passes: local events are always read on top of the checkpoint).
`receipt_fold` now refuses only deferred or missing history, like the verbs. Not done: reusing the one store-origin
lookup (`identity_log.rs` `read_stream`) in `receipt_fold` needs a shared helper in `identity_log.rs` or
`event_store_clone.rs`, both outside this unit's write scope.

### Original finding (historical): request-socket assumption was false

Source evidence:

1. `apps/fgos/src/main.rs:361` asks `confined_head_call` before normal routing, but falls through when it returns None.
2. `apps/fgos/src/routing.rs:651` forwards question **list**, session **read/type**, supervisor queue/plans and slots.
   Its fallback at line 684 returns None for plain `answer`, `session list`, and `questions show`.
3. `apps/fgos/src/wiring/questions.rs:875` separately forwards question **write** subverbs through the head socket;
   the existing real route test proves a secretary's `questions answer` records `by: owner`, `via: secretary`.
4. Plain Work `answer` is different: `bin/fgos.mjs:1689` calls `answerAwaiting` locally. The hot-lock implementation
   still creates `.hot.tmp-*` at `src/state/hot-lock.mjs:146`. It is therefore not valid to claim that every head
   `fgos answer` reaches the permission table or can never attempt this write inside the cage.

Required out-of-scope work (not performed):

- `apps/fgos/src/routing.rs`: close the generic argv-window gaps, particularly Work `answer`, without adding a
  permission grant. The existing table must still decide ask/deny. Add coverage there or in this phase's host test.
- `src/cli/command-registry.mjs`: update the hook command description, which still says it reads only the cached view.

These paths are in the result claim's `needsWrites`. The routing gap needs lead/supervisor coordination; it is not
an owner-direction question. The successful `questions answer` proof is not substituted for plain Work `answer`.

## Verification

Commands used `set -o pipefail`, with cargo output piped through `tail` (one summary used `grep` plus `tail`).

| Command | Final result |
|---|---|
| `cargo test -p fgos-questions` | PASS, 40 tests across crate integration suites |
| `cargo test -p fgos --test questions_head` | PASS, 11 reported tests; one existing bwrap proof returns early on this host |
| `cargo test -p fgos --test questions_head --test questions_hook --test questions_verb` | PASS, 11 + 4 + 5 reported tests |
| `cargo test -p fgos --bin fgos wiring::questions_hook::tests` | PASS, 5 tests |
| `git diff --check` | PASS |
| `node scripts/doc-health.mjs` | REFUSED: `git-floor-probe-failed`, Read-only file system; not a green documentation gate |
| MDView preview | REFUSED: attempt to write a readonly database; no preview URL available |

During implementation the additional hook suite caught machine-state creation outside a repository. The disk-only
repository probe fixed that regression; all four existing hook tests passed afterward. No proof was weakened.
Third-party `arraydeque` lifetime warnings remain in compilation output; they are not CLI runtime warnings.
Full `npm test` / `cargo test --workspace`, release activation and live confined-head checks remain integration work.

## Documentation and impact review

`fgos doc locate --dir /home/vantt/projects/forgent --draft-file <this-report> --json` returned ready/non-partial;
rank 1 was `docs/platform/questions/spec.md`, section 3. Grew sections 3 and 8 and corrected the existing head-read
routing statement in section 4. Locate mentions: section 3 updated; section 8 updated; section 5.1's recipient
`questions list` mention unaffected; section 11's historical view decision unaffected. The index worker itself could
not start because the host filesystem is read-only, but locate returned existing indexed results.

`fgos dispatch decide --for impact-analysis --json` returned configured=true, mechanism=unavailable,
reasonCodes=[tool.missing], provider gitnexus missing. Impact-analysis proof is degraded, not confirmed. Manual search
checked the CLI provider, completion writer and receipt-hook consumers; list/show result types and write semantics
remain unchanged. Self-review checked stale/missing-view behavior, named stream failures, durable-write warnings,
read-only CLI behavior and permission-table boundaries. No new configuration, runtime tool or permission grant was
introduced. The integration phase owns the plan's changelog. Journal/board updates were not made outside the
assignment's explicit write scope.
