# Closing report: a reboot that renumbers disks no longer locks the repository

Landed on main as `6aeedca93e` on 2026-12-23 20:13. It takes effect on a machine once a release that carries it is
activated.

- Release check: ticket `c-624704-1798010594121` on tip `16e0250aa7`: `noNewRed` true. Node, Rust and the authority check
  exit 0; `cargo fmt` is red and inherited from the branch point.
- That tip was not the one landed. The land was refused because main had also changed the generated file
  `packages/git/contracts/mutation-census.v1.json`, so main was merged twice (`0b35796fa9`, `2631c4a6d2`) and the file
  generated again. Apart from that file, and the two lines main removed from `apps/fgos/tests/all.rs`, the plan's change is
  byte for byte the one the release check passed. The release check was not repeated on `2631c4a6d2`: the domain doctrine
  asks for take, regenerate, commit and land again on a conflict in a generated file. What ran instead: on the first merge
  the affected tests and `cargo check --workspace`, on the second the census test, with both reviewers passing each.
- On the first merge one of the two reviewers ran out of its tool timeout before the whole git and event store suites
  finished; what had finished was green. On the second merge those suites were not run, on purpose.

## Criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | `common_dir_identity.rs` builds the one form; event store, journal and worktree admin records use it. The second search for persisted device numbers found nothing beyond the four of row `p-3h6j6f7nkt` |
| 2 | met | copy tests in `common_dir_identity` and `doctor::git` |
| 3 | met | alias tests in `common_dir_identity`, `registry_identity_layout`, `renumbered_device` |
| 4 | met | `doctor::git`, 41 tests |
| 5 | met | `doctor::git` tests of the mapping fix |
| 6 | met | `renumbered_device`, both tests, run by the release check outside a sandbox |
| 7 | follow-up, live-proof `lead:SUPERVISOR` | see below |

## Follow-up of criterion 7

Owner persona: supervisor. Due: 24 hours after the release that carries this plan is activated, or at the first reboot of
fg-server2 after that. Proof: `fgos questions` and one land work with no hand repair, and `stat -c %d .` shows whether the
device number changed.

## Rows to open (outside this plan's footprint)

1. `fgos worktree create` on a renumbered repository names the cause (`repository-identity-changed`) but not the
   identities or the doctor fix: `Error::git` in `packages/execution/checkout/src/error.rs` drops the diagnostic.
2. The generated doctor catalog names the first registered fix that lists a row, so `git-operation-journal` and
   `git-repository-config` show the identity fix: `scripts/render-doctor-howto-tables.mjs`. The how-to carries a note.
3. `fetch_mapping_provenance` in `packages/git/rust/src/driver.rs` still turns every journal error into `git-wal-unreadable`.
4. The harness verification and the census script build in a shared Cargo target that holds another tree's crates
   (friction `stale-shared-cargo-target`).

## Review remarks not acted on

The validation of the last merge step had two reviewers with remarks: some citations in the validation report pointed at
the wrong line, and the branch did not yet hold the newest main. The second was the step itself. Neither named a defect in
the change.

## Runs and cleanup

- Three cases stay open, since a lead may not close one: `wf-run-1797982709501-ff11e2de`,
  `wf-run-1798000338041-e6daea43` and `wf-run-1798030472102-f369032d` (the approved extra case for merging main).
- The first case kept its binding to the plan worktree, so that worktree was removed (clean, every commit on the branch;
  only build output, logs and copied skills were discarded) and the same branch was checked out in a new one for the extra
  case. The land removed that one and the branch.
- Left to remove: worktree `261223-0017-reboot-keeps-repository-identity-p04` and its branch, tip `befa7c2bdf`, which main
  holds.
- The land's answer notes `kept land-726591-1798031591418186740-1: land-cleanup-deferred: operation-id-conflict`. No
  checkout of that name was found on disk; the deferred cleanup belongs to the land door.

## Known limits, accepted

- With no `store.json`, one event append mints a store, after which the doctor can repair a journal whose machine was
  never proven; the inode check still holds.
- On a filesystem other than ext4 and btrfs, a second renumbering drops the name between the first two from the aliases.
- `cargo test --workspace` never passed in the units' own verification; the release check decides instead.
- The red-team seat of the last two units never ran (no report from its provider); an independent read-only review took
  its place for the first of them and found the defects fixed in `16e0250aa7`. The last unit has one reviewer, which passed it.
