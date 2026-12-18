# Phase 2: the refresh onto main is blocked for the lead

## State

- The park on phase 2 is lifted. Plan 261217-2007-macos-git-wal-port is `done` (landed `d4435ad19d`), and `/home` has
  42 GB free. Phase 2 is `running` again.
- Plan branch `macos-event-store-native-file-identity/plan`, tip `e0fc2959d6`, pushed. The `event-store-macos` run
  50223804136 on that tip is green. Steps 1 to 4 of phase 2 are done. Steps 5 and 6 are left: verification, closing
  gate, land, and the closing report.
- Branch point `9035753703`. Main is now `88a990c215`, 149 commits ahead.

## Why the land cannot go yet

Since the branch point, main changed two files this branch also changes. The land door would refuse with
`land-base-overlap`, so the branch has to be rebased onto main first:

- `.github/workflows/ci.yml`, job `cross-os-macos`: the comment above `cargo test`. Main rewrote it for the Git journal;
  this branch rewrote it for `fgos-event-store`. The crate list itself changed only on this branch.
- `docs/platform/packaging-distribution/spec.md`: the bullet "CI legs are advisory". Both sides edited the same sentence.

The lead cannot rebase:

- The plan worktree and its git directory are read-only to the lead (`Read-only file system`).
- `fgos workflow propose` answers `host-output-unreadable`. Its JSON is cut at about 2250 bytes, before the refusals,
  even for a one-line slice list. This is friction `workflow-propose-output-truncated`, which the macOS WAL lead met
  on 2026-12-18. Without a case, `fgos run --sync` is refused `lead-run-outside-case`.

## Merged text for the hand refresh

Rebase `macos-event-store-native-file-identity/plan` onto `main`. On conflict, use the text below. It keeps every
change from both sides.

`.github/workflows/ci.yml`, the lines between `crate, and any crate added later, runs. ...` and `- name: cargo test`:

```yaml
      #   fgos-event-store is not listed: its own tests run on macOS, and the tests that need a Git
      #   write or the supported-platform switch are gated inside the crate (event-store-unsupported-
      #   platform, git-wal-unsupported).
      #   The crates named below still need the Event Store switched on (event-store-unsupported-platform,
      #   p-zsy3fmbcpd), holder listing or the native lock (borrow-unsupported); row p-6vo5qjaaks carries
      #   the spawn red of the fgos app and git crates.
      #   The git journal runs on macOS (proved by git-wal-macos.yml). fgos-git stays out because
      #   its tests borrow the holder lock, which has no macOS driver (borrow-unsupported): p-ciwn2xwl4i.
```

The crate list takes the branch side, without `fgos-event-store`:

```yaml
            fgos fgos-questions fgos-work-state fgos-git fgos-checkout fgos-holder-lock fgos-mailbox \
            fgos-execution-engine fgos-run-supervisor fgos-distribution fgos-observe; do
```

`docs/platform/packaging-distribution/spec.md`: in the "CI legs are advisory" bullet, take main's text and change only
the macOS crate sentence to:

> macOS leaves out the crates that need the Event Store, holder listing or native lock (`fgos`, `fgos-questions`,
> `fgos-work-state`, `fgos-git`, `fgos-checkout`, `fgos-holder-lock`, `fgos-mailbox`, `fgos-execution-engine`,
> `fgos-run-supervisor`, `fgos-distribution`, `fgos-observe`; rows p-zsy3fmbcpd, p-6vo5qjaaks, p-ciwn2xwl4i); the Event
> Store crate's own tests run on macOS, with in-crate gates for the tests that need a Git write or the
> supported-platform switch. The git journal runs on macOS (proved by `git-wal-macos.yml`); `fgos-git` stays out
> because its tests borrow the holder lock, which has no macOS driver (`borrow-unsupported`, row p-ciwn2xwl4i).

After the rebase, run `node --test test/repo/ci-workflow-advisory-legs.test.mjs`, then push the plan branch with
`--force-with-lease`. The push starts the `event-store-macos` run again.

## What the lead does after the refresh

Read the new `event-store-macos` run. Then run `fgos coding verify --base main` and
`fgos release check --worktree /home/vantt/projects/forgent-worktrees/261217-2009-macos-event-store-native-file-identity-plan`.
Then `fgos land macos-event-store-native-file-identity/plan`, the closing report, and the plan set `done`.

## Step 3 of phase 2 becomes debt (criterion 8, `debt-ok`)

Step 3 says to lift the in-crate gates that name only a Git write once the journal port is on main. It now is. That
edit touches 20 test files and needs more macOS runs, and each of those runs needs a writing case that the lead cannot
open while propose is truncated. The plan closes without it. The remainder goes to p-zsy3fmbcpd, which already asks
for the whole crate on macOS. The closing report names it as debt.
