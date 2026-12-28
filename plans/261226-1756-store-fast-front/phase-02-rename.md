# Phase 2: Rename to Store

Capability: `code:implement`. Decisions: §6.12 (owner's order, round 48).

## Inputs
- Discussion §6.12. The set of files: `git grep --cached -l -i -E "event[-_ ]?store"`, 373 files outside `plans/` and `CHANGELOG.md`
  on 2026-12-26. Without `--cached` a linked worktree leaves out the files under `.fgos/`, which it does not hold.
- `packages/config/rust/src/{snapshot,provider,write,migrate,relocate,retired,event_store}.rs`,
  `packages/config/contracts/migration.v1.json`, `apps/fgos/src/wiring/scheduler.rs`.

## Files
The phase's footprint in `plan.md`. `.gitignore` and `.githooks/pre-commit` carry the old name in one comment each; the lead widens this
phase by those two paths before it starts (Host steps in `plan.md`). `.fgos/config.yaml` is not written here: a linked worktree has
no copy, and the release in use does not know the key yet. No new behaviour except the configuration move.

## Steps
1. Move `packages/event-store/rust` to `packages/store/rust/store` (crate `fgos-store`), its contracts to
   `packages/store/contracts`, and `docs/platform/event-store` to `docs/platform/store`, with `git mv`.
2. Rename the component in the authority model, the doors, the doctor rows, the refusal codes, modules, tests, the CI workflow file,
   file names, and the text of skills and documents in use. `event-store-*` becomes `store-*`, except where that name is taken or says
   something else:

   | Old | New | Why |
   |---|---|---|
   | `event-store-missing` | `question-stream-missing` | `store-missing` is git's fault class for a directory without `.fgos/` |
   | `event-store-unavailable` | `store-open-failed` | `store-unavailable` is the supervision queue's own code |
   | `event-store-store-moved` | `store-moved` | the plain rename repeats the word |
   | alias `event-store-core` in the authority model | removed | phase 3 declares `store-core` as a component of its own |

   Before the first edit, list every new code, row id and operation id, and search each one; a hit with another meaning gets a name of its own in
   this table's style, and the lead adds it to the table in `plan.md`.
3. Keep the old name in these places only; they are the allow list of step 6, one line each with its reason:
   - what §6.12 names: `refs/fgos/events/...`, event types, the JSONL format, `fgos events`, and historical text (`plans/`,
     `docs/history`, `docs/decisions`, `docs/distillery`, dated entries of decision histories, `archive/`, `CHANGELOG.md`, and the
     changelog fragments of other changes);
   - what stored data fixes: the commit author `fgOS Event Store`, its address and the message; and `event-store-sync`, the writer name in
     `sync.rs` that git's recovery journal hashes into each operation. Renamed, a chain that the old release finished but did not
     compact would refuse every later sync of that ref;
   - the configuration move: the one place that reads the old key (step 4), the writer that keeps both keys equal, their tests, and
     the retired path `eventStore.rebuild` in `migration.v1.json`;
   - guards that must go on catching the old symbols: the door rows `retired-node-git-and-event-store-doctor-rows.yaml` and
     `retired-node-init-code.yaml`, and the retired-symbol pattern in `test/architecture.test.mjs`;
   - captured or historical data: `packages/agent-protocol/contracts/fixtures/**`, those files of `packages/config/contracts/fixtures/**` that show an
     old configuration, and the `history/` directories under `docs/platform`;
   - texts about the rename itself: this plan's changelog fragment, the old-name test, and the head test of step 5;
   - `.fgos/config.yaml`, which holds both keys until the later upgrade, and `.fgos/instructions/effective/rules.json`, which is
     generated from `core/instructions` (the test reads the source; the pre-land verify regenerates the copy).
   The lock names `event-seal` and `event-append` stay too: an old process must still meet the same lock.
4. Move the configuration key `eventStore` to `store`.
   a. **Read it in one place, per file, before the layers merge** (`load_sources` in `snapshot.rs`): in the project file, in the main
      checkout's project file and in the global file, each key under `eventStore` that the same file does not set under `store` counts as set under
      `store`. The standard holds only `store`. So a project's own old key still beats a global `store`, also when it is 0. Keep the origin
      pointing at the old key's line. Everything after the merge knows `store` only.
   b. **A dotted key** that starts with `eventStore.`, or is `eventStore` itself, resolves under `store` at the entry of `effective_value` and `config show`, because
      a project's own scheduler row may name it. `core/config-standard/scheduler.yaml` names `store.sync.intervalSec`.
   c. **The upgrade** is one more repair in `packages/config/rust/src/repair.rs`, run by `fgos setup` and `fgos doctor --fix`; until it
      runs, a. already gives the right values. It adds `store` with the same values to each file that holds `eventStore`, keeps a backup, and leaves the old key
      for releases that still read it: this repository sets `sync.intervalSec: 60`, and an old release that no longer sees it would
      fall back to 300, or publish where a project chose 0. `relocate.rs` moves accounts and tokens and is no key rename: write this
      as its own step.
   d. **The new config door**, for `set`, `unset` and `patch`, applies every change to both keys whenever the file holds `eventStore`, also
      when it holds no `store` yet and also when the new value equals the standard. Otherwise the old value would silently stay in force. The
      repair that removes redundant values leaves both sections alone while the old key is there.
   e. **The config door of an old release** writes only `eventStore`. The new release cannot tell which value is newer: `store` wins, and
      `fgos config check` and `fgos doctor` get a warning row that names the key, both values (none of this section is secret) and the
      `fgos config set` command that makes them equal. They judge the raw file, not the snapshot, so the row is computed there. The same
      place stops calling the kept key unknown, and says that older releases still read it.
   The old key is removed by a later upgrade, once no active machine and no project sharing the global file runs a release that reads it.
5. In `packages/run-supervisor/rust/src/head_request.rs` a head waits on a ticket when the route of `questions answer` reports a busy lock,
   and that route runs the activated release, which may be older or newer than the head. Compare the code by its ending,
   `store-lock-timeout`: both spellings match and the old name is not kept. A head that started on the old release before the rename
   cannot be changed: until it ends, a busy lock answers it with the refusal instead of a wait. The refusal comes before anything is written, so the same command
   can be sent again; say so in the changelog fragment. Search for any other place that compares a code received from
   another process and treat it the same way.
6. Add `test/store/old-name.test.mjs`: the old name, in contents **and** in paths, occurs only in the allow list, and every line of the allow list
   still matches something. It reads the files as they are in the working tree, new ones included
   (`git grep --untracked`, and `git ls-files --cached --others --exclude-standard` without the paths that no longer exist), and the
   index only for `.fgos/`, so it is right before a commit as well as after one.
   Add `packages/config/rust/tests/store_section.rs` by renaming `event_store_section.rs` and adding: project file, global file, both
   keys, neither; a global `store` with a project `eventStore.sync.intervalSec: 0`; the two sections of one file each setting a different key; an edit through
   the previous release's door; `set` to the standard value and `unset` in a file that holds only the old key; a chain finished by the
   old writer name that does not stop a sync (in the store crate's tests); the scheduler's `mailbox-sync` row staying at 60 s in a project that sets 60 under either key; a move interrupted halfway; and
   the previous release reading a file that was already moved.
7. Regenerate with the command in `verify.regenerate.run`.
8. Commit the moves and the mechanical rename as one commit, the configuration move and step 5 as a second.

## Verify
`fgos coding test run --base store-fast-front/plan`, then `node --test test/store/old-name.test.mjs`. Pass: no new red; an
installed old-release project upgrades with no hand edit (the test of step 6); a head test in which the route answers either spelling
waits on a ticket. The manifest and JSON answers differ from the branch point only in the names of step 2. Then land point one, and the
host step for this repository's own configuration.

## Rollback
Revert the two commits. The old key is still in every file, so nothing needs restoring.
