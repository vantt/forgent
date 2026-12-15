# Closing report: narrow test evidence

Measurements and evidence: [measure report](measure-261213-narrow-test-evidence.md). Review findings and what was done
with each: [dispositions](lead-261214-2153-p06-review-dispositions.md).

## Outcome

- A change to a Rust test file selects 10 to 12 Node test files (377 before). A change in a crate that the addon does not
  link, such as supervision or questions, selects 216 (374 before the last fix).
- The workspace has 116 Rust test targets (360 before), with no test lost and a guard that names any file or nested suite
  that no target builds.
- The land test takes 63 s (651 s in the 2026-12-11 clean run). The release check sizes its Node concurrency from memory.
- CI's Linux `cargo (workspace)` job passes clippy and the whole `cargo test`.

Last lands: `cd7eda1666` (phases 6 and 7 finished), `7e31d09824` (a probed host is no dependency).

## Named debt

Accepted by the owner on 2026-12-15 (answer A to q-nrplt3as56, given in the lead's chat):

1. **Criterion 2, median of Rust source commits: 375, asked at most 250.** 346 of 501 test files load the addon, which
   links 26 crates. Less needs tests that depend less on the addon.
2. **Criterion 3, median of JavaScript commits: 378 on the latest 40 commits, asked at most 30** (9 on the plan's
   original 40). A contract JSON counts as a change of every crate of its package; the plan lists this under Non-goals and
   as idea 4.

Criterion 13 (`debt-ok`):

3. **`closing-block` ten runs: not measured.** The lead cannot write in a worktree, and in a unit all ten runs stop in
   the setup step: the sandbox hides the host's processes, so `fgctl init` refuses
   ([runs](closing-block-261215-ten-runs.md)). Its tests passed in both whole-suite runs of the closing gate on this
   machine. No cause was looked for. Row `p-5ltd7wkj7v` stays open.

## Follow-ups

- **Refresh the live dependency map** (owner or an unconfined session): `node scripts/test-affected.mjs refresh` in the
  main checkout. It still uses the map of 2026-12-10, so selections there keep the old extra picks until then.
- Recorder limits, stated in its header or found in review: a host started through a shell variable or PATH, by a
  generated script, by native code, or through `promisify(execFile)` is not recorded. The last has no user today. On
  Windows the lock borrow starts the host natively; a map recorded there could miss that.
- The draft plan `261030-1029-harden-gate-door-two-levels` names Rust test targets that are now modules of `all`. The
  same holds for drafts that name `sources`, `discussion_source`, `definitions` or `core_loops`.
- Lead skill sentence about `--test` (plan.md, handoff): not taken; `fgos-lead` still says "name the tests the phase file lists".
  Follow-up for the secretary.
- The slow git WAL test that held the closing gate for about half an hour is row `p-wqhrcfrpbq`.

## Closing gate

No new red. Rust and authority checks exit 0; the two Node reds left are the config doc line (trunk) and a 5 s host
timeout under load that passes on CI (`p-o75wztejlh`). Details in the measure report.

## Trunk red, not from this plan

Config doc line `p-ul4fzg7m7f`; Windows compile `p-c7joj4gc6v`; Windows consumer proof `p-n7d7akmonw`; macOS
`p-6vo5qjaaks`.

## Worktrees and branches left (nobody forces them, per the supervisor)

| Worktree | Tip | Replaced by |
|---|---|---|
| `...-p01` | `9840fbddb6` | `54965813e8` |
| `...-p04` | `b97033ee5c` | `208ed15163`, `443f93c6f9` |
| `...-p05` | `cd3b0d945c` | `37c15ae501` |
| `...-p07` | `65255340f0` plus uncommitted work | `b9a49a614a`, `d703a99ece`, `cd7eda1666`; saved in `lead-261215-1505-p07-worktree-uncommitted.patch` |
| `...-p08` | `11365d0079`, only the ten-runs report | the report is landed with this plan directory; one regenerated census file is modified there |
