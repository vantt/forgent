# Linux-first release: escalated to the full path

Row `p-wh7nw2jfbr`. Nothing is implemented. The fix must edit `.github/workflows/release.yml` and
`.github/workflows/release-assets.yml`; `.github/**` is in the fast lane's `guarded` list
(`packages/supervision/contracts/plan-vocabulary.v1.json`), so the widen refused `fast-lane-not-small` (ticket
`c-2705-1797401026628`). No variant of the fix avoids these files. The worktree
`forgent-worktrees/261216-1300-fast-p-wh7nw2jfbr-p01` (branch `fast-p-wh7nw2jfbr/p01`) is kept and has no changes.

## Observed (gh run 49522923559, rc.31)

- `publish` has `needs: [assets, suite]`. Both calls run `release-assets.yml`, whose matrix holds Linux and Windows, so
  one Windows failure fails both.
- `compare addon digests` needs both matrix jobs as a whole. A Windows failure skips it, so Linux addon
  reproducibility is not proven either (skipped in both calls on rc.31).
- `cross-os-macos` and `cross-os-windows` already carry `continue-on-error: true`. Whether a failure there reaches
  the caller's `needs.suite.result` is not confirmed: none of the release runs inspected had only those legs failing,
  and no primary GitHub source was found. The design below does not depend on it.
- Every other job of the rc.31 suite was green, all of them on Linux.

## Proposed design (not built or tested)

1. `release-assets.yml`: make the addon comparison one job per target, run with `!cancelled()`, so the Linux comparison
   runs when Windows fails.
2. `release.yml`: `publish` keeps `needs: [assets, suite]` and runs with `!cancelled()`. Its first step reads this run's
   jobs (`gh api .../actions/runs/<id>/jobs?filter=latest`, paginated, needs `actions: read`) and refuses unless every
   job except `publish` itself and the named Windows and macOS legs concluded `success`. A skipped or unknown job
   refuses.
3. Windows assets ship only when every job named for `x86_64-pc-windows-msvc` is green; otherwise that part is dropped
   before assembly. The Linux assets stay mandatory.
4. The release notes name each platform not published (Windows when dropped, and macOS), ahead of the generated notes.
5. A tag without a pre-release suffix still needs every target, because the row covers only release candidates.
6. Tests: extend `test/scripts/release-packaging.test.mjs`, running the gate step's own text against recorded job
   lists (all green; Windows red; Linux red; Linux comparison skipped). Its existing regex on `needs: [assets, suite]`
   still holds.
7. Docs that state the old rule: `docs/platform/packaging-distribution/spec.md` ("only when both pass does the publish
   job run", and the advisory-legs bullet), step 5 of
   `docs/knowledge/how-to-cut-a-fgos-release-tag/cut-a-fgos-release-tag.md`, and one `changelog.d/` fragment.

Footprint for the full plan: the two workflows, the test file, the two docs and the changelog fragment.

## For the planner

The criterion "the next rc appears on GitHub with Linux assets" can be proven only after land, when the supervisor
tags. Mark it `[core][live-proof: supervisor]` in the full plan, or the plan cannot close at land.
