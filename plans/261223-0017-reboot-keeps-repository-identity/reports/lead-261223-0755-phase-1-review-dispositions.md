# Phase 1 review: findings and dispositions

Commit reviewed: `66335a8f84`. Sources: the unit's reviewer and red-team seats, and one independent reviewer. The lead
checked each accepted finding against the code. This file is the brief of the fix unit.

## Accepted: fix in phase 1

1. **The record is read without the journal's trust checks.** `read_record` (`common_dir_identity.rs`) uses
   `read_capped`, a plain `File::open`: it follows a symlink, blocks on a FIFO and accepts a file others can write. Read it
   as `wal.rs` reads journal records: no-follow, non-blocking, regular file, owner and mode checked, refused as
   `git-wal-path-unsafe`. `load`, `accepts`, `ensure` and `repair` all go through that one reader; reuse the existing one, do
   not copy it. A `journalIdentity` or alias whose inode is not that of the common directory makes the record malformed.
   Tests: a symlink, a mode 0666 file and a name with another inode are each refused.
2. **New chains can be begun under an unconfirmed name.** With chains under another name and no record that counts,
   `Wal::with_filesystem` takes the present `<device>:<inode>` and `begin` accepts it, so the journal ends with two names and
   `repair` may refuse. `begin` must refuse with the same `Renumbered` or `Untrusted` answer `inspect` gives, until the
   repair. Opening stays possible. Extend `without_the_record_the_journal_is_refused_until_a_repair_names_the_old_device`
   with a `begin` that is refused before the repair and succeeds after it.
   Limit: a journal with only compacted receipts and no record must still accept `begin`. It works today on an ordinary
   upgrade, and refusing it would lock a healthy repository.
3. **`repair` cannot replace a malformed record.** `load` and `ensure` stay strict; `repair` treats a malformed record as one
   that does not count and replaces it, still under the inode check. The malformed error names
   `fgos doctor --fix --only git-common-dir-identity`. A record refused as unsafe (item 1) is not repaired silently: it stays
   an error that names the path. Test the malformed case.
4. **Three behaviours have no test that fails without them.**
   - An alias that is not the `journalIdentity`: a record with an `fsid:` `journalIdentity` and a device alias; `accepts` is
     true for the alias and a chain carrying it passes `inspect`.
   - The `registration_identity` a real worktree move or remove records equals `of_path` of the admin directory.
   - `repair` refuses two unfinished names.
5. **`unused_mut` on Windows** in `record_dir`: make it compile without the warning.
6. **Git spec**: say that a journal with only compacted receipts and no record takes the present name at its next operation,
   so a retry of an older operation id is refused as a conflict; and that changing the filesystem UUID needs the same repair
   as a renumbering.

## Answered, no change

- `repair` takes the `.fgos` directory and `journal_names` is public: needed for the lock and for the doctor row of phase 4.
- `fgos coding test run` was not run by any seat, because of their sandbox. The lead runs it before phase 1 is accepted.
- `fgos-terminal-control` failed once in a workspace run and passed 115 of 115 alone; the branch does not touch it. The
  lead's comparison with the branch point decides.

# Phase 2 review: findings and dispositions

Commits reviewed: `ad9d8ade44`, `d9b91e1f3d`, both in `apps/fgos/src/wiring/doctor/git.rs`.

## Accepted: fix in phase 2

7. **The secondary `origin` repair skips the URL comparison.** With another `eventStore.remote`, `origin_obsolete` alone puts
   `origin` in `repairs`, and `ensure_fetch_mapping` then approves its present URL. Judge every repair target with
   `mapping_record`: a target whose record names another URL is left alone and named in the message. Extend
   `an_obsolete_legacy_mapping_on_the_origin_or_the_configured_remote_fails_the_row_and_the_fix_repairs_each` with an
   `origin` that has a prior approval of another URL.
8. **Approvals that cannot be ordered are taken for no approval.** `fetch-provenance-order-unknown` means several approvals
   exist, each with a URL. Record again only when every approved record of that remote names its present URL; if any names
   another, answer `RemoteChanged`. Read them through the public journal API of `fgos_git` from the doctor file. If that API
   cannot list them, refuse with a message that names the state, and say so in the report. Keep the test
   `approvals_that_predate_the_config_sequence_and_cannot_be_ordered_are_recorded_again` and add its moved-URL counterpart.

## For a backlog row, not this plan

No verb lets a person accept a deliberate change of the remote URL; only restoring the old URL clears the row.

# Result of the combined fix

Commit `8c42ce5389`. Items 1 to 8 are done; both second-round reviewers passed it with no finding, and the lead read the
diff against the list. Seat results: `common_dir_identity` 11 of 11, `worktree` 23 of 23, whole `fgos-git --test all`
265 passed and 8 ignored, `doctor::git` 33 of 33 (link-only workaround). Not proven: a Windows build for item 5, and "no
new red" against the branch point, which the case gate and the release check decide.

# Phase 3 review: findings and dispositions

Commit reviewed: `5ae25a76b4`. The seat reviewer passed it. The red-team seat never ran (one executor left no report, the
other was out of quota), so an independent read-only review took its place: no blocking finding, three minor ones. It
removed `ensure` and made `accepts` strict in a scratch copy, and both new tests failed each time.

1. An append whose `<common dir>/fgos` is group-writable succeeds and records nothing. Accepted: the event-store spec says so
   (with the refresh below), and the doctor row of phase 4 reports a record that is missing (step 6).
2. While `ensure` answers none on a journal with chains, each append reads the journal under the append lock (about 0.36 s
   for 1290 chains, debug build). Answered, no change: such a journal is itself reported and repaired, and the state ends there.
3. An unreadable or unsafe record, or a read-only `fgos` directory, refuses an append that used to work. Accepted as the
   intended strictness; the spec and the doctor row name the correction.

The phase also changed `packages/git/rust/src/common_dir_identity.rs` (public `inode_of`), outside the unit's declared writes and
inside the plan footprint: the alternative was a second inode parser.

`cargo test --workspace` as the harness runs it exited 101 after both last units. Proven: `fgos-terminal-control` fails at a soft
open-files limit of 1024 and trunk fixed it in `941faf8b8c`, after this branch's base; `fgos` cannot link in a sandbox without
ONNX Runtime, on the base too. Suspected, not proven: the 16 s failure came from the shared Cargo target being trimmed
during the build. The 28 s failure is unexplained.
