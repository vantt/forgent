# Phase 1: Print the warning once per process

Parked: the run frame (at most 8 runs, 3 of them writing) awaits the owner's approval. Lifts: q-ys725inweo.

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `packages/git/rust/src/worktree.rs`: `worktree_not_live` and its callers (`rg -n "worktree_not_live|warned"`), and
  `cwd_owner_requires_judgment` with its unit test.
- `test/git/worktree.test.mjs`: the loop `for (const action of ['remove','relocate'])` and the case
  `Worktree remove preserves a live cwd`.
- `docs/platform/git/spec.md`: the section 3 paragraph that starts `2026-10-19 (phase 03 host gate)`, and section 20.

## Files

- `packages/git/rust/src/worktree.rs`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `test/git/worktree.test.mjs`
- `docs/platform/git/spec.md`
- `changelog.d/261224-0529-one-unreadable-cwd-warning-per-run.md` (new)

## Steps

1. Change the proof first. Replace the two generated cases (`remove`, `relocate`) with one Linux case that, in one child
   process, starts two non-dumpable `python3` processes outside the worktree, relocates the worktree, then removes it
   from its new place. Keep the checks that each operation took effect. Assert that stderr holds exactly one line
   starting `warning: worktree-cwd-unreadable` and that this line holds `pid=<pid> comm="python3` for both processes.
   Other processes of the machine may be in the line too, so never compare the whole line. See it fail on the old code (where it runs: Verify).
2. In `worktree.rs` add one private `static` `AtomicBool` beside `worktree_not_live` and drop the `warned` parameter
   from that function and every call site. Remove the `BTreeSet` import only if nothing else uses it.
3. In the scan loop keep the refusal check as it is. Where the warning is printed today, collect
   `pid=<pid> comm=<name:?>` instead, only while the flag is unset, with the same conditions as now (unreadable `cwd`,
   `cwd_owner_requires_judgment`, not absent or zombie) and the same fallbacks for the name.
4. After the loop, if anything was collected and `swap(true)` on the flag answers `false`, print the one line with the
   entries joined by `, `. Do not set the flag when nothing was collected.
5. In section 3 of the git spec, change the host gate sentence to say that one process prints at most one stderr warning
   line, naming the pid and comm of the unreadable processes that check found. Add one entry to section 20 with the
   cause and the decision.
6. Add the changelog fragment, one bullet starting `- Fixed:`, in the words a user of `fgos land` would recognise.
7. Run the project's `verify.regenerate.run` (`.fgos/config.yaml`) and commit what it changed.

Write no plan id, phase number or decision label in code comments or test names.

## Verify

These are independent and can run side by side:

- `cargo test -p fgos-git` passes.
- `node scripts/run-tests.mjs test/git/worktree.test.mjs` passes on Linux, with the new case run, not skipped. It proves
  criteria 1 and 2.

The second command loads the Git addon built from this worktree, and a confined worker cannot write that build
(`.fgos` is read-only there; it fails with `git-addon-unavailable`). The lead gets it run outside the cage; where the lead
is confined too, the closing gate `fgos release check --worktree <path>` runs it on the host. A confined unit proves only
the first command and says so in its result; it never skips or weakens the case to pass. The same holds for the failing
run of step 1.

Then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
