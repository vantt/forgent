# Closing report: finished claim and presence transfers leave the Git journal

The change is on main as `b86e8e2957` (land ticket `c-38314-1798129980726`). Its five files are identical to the tested
commit `f30d1f3e03`. It takes effect with the next activated release.

## Acceptance criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | `compaction_drains_settled_transfer_chains_and_keeps_an_interrupted_one_recoverable` in `packages/git/rust/tests/incidents.rs`. That it fails on the old rule is the implementing worker's report |
| 2 | met | `cargo test -p fgos-git` passed in every merge run (worker reports), and no test of the crate is red in the last two gates |
| 3 | met | `docs/platform/git/spec.md`, the Compaction item and section 20 |
| 4 | live proof, owner supervisor | follow-up below |

**Live proof of criterion 4.** Owner: supervisor. Due: 24 hours after the release that carries this plan is activated. On
fg-server2, `fgos doctor --json`, check `git-operation-journal`: `retainedChains` below 800, and `pendingCount` 0 in at least
one of three reads a minute apart. The land itself read 11,612 journal entries; that is a different count and no proof.

## Closing gate

The last gate had one new red, and the branch landed on the owner's exception `q-catvndz5nq`, not on `noNewRed`. The red is
`two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`, failing with `lock-busy
waited_ms=10000`: the test and symptom of row `p-ln6kvsltgm`. The plan does not touch the add path. The test was not rerun
alone on the branch.

| Gate | Tip | `noNewRed` | New red |
|---|---|---|---|
| `c-13029-1798080552394` | `a37fd8f2d3` | false | the receipt-hook stream test (added to row `p-lkankv25yz`) |
| `c-17247-1798086066081` | `a19777124d` | false | the advance-lock overlap test (`p-6adhm5lsgo`) |
| `c-19092-1798089760172` | `a19777124d` | true | none; main had changed our files meanwhile |
| `c-24578-1798097094994` | `8e9b13134a` | false | three tests: `p-ln6kvsltgm`, `p-jad2fnogoq`, `p-jsmjpfypeq` |
| `c-32026-1798110289721` | `163f4ab552` | true | none; land refused, `d4f6a66f74` had removed the tracked census meanwhile |
| `c-36348-1798120859232` | `f30d1f3e03` | false | `p-ln6kvsltgm` only |

Fixes for the add-lock, fast-lane and advance-lock tests and the `agy` updater reached main at 22:39, after the last gate
started. They were not in the tested commit.

## What differs from the usual path

- The red-team seat of the implementation run never ran (OpenAI usage limit). An independent read-only review replaced it; see
  `lead-261224-0939-review-dispositions.md`. After each merge the lead compared the code and test changes with the reviewed
  ones: identical.
- The last merge commit was made by the owner by hand (`q-cqegfcdael`). The runner refused it with
  `pre-existing-dirt-vanished`, because the correct merge deletes the conflicted census file. The lead checked the commit byte
  for byte against the worker's result before the gate.
- Three merge runs settled `findings` because their own `cargo test --workspace` was red without naming tests; the third
  merge run settled `findings` too, and its record was not opened. The closing gates are the test proof.
- `fgos coding verify` was not run: the lead has no grant for it.

## Left over

- Row `p-zwj5ea3d3a`: the drain can compact a chain just before the finisher's last directory sync.
- Two test gaps, deferred in the dispositions: a `remote-*` id on an ordinary ref, and push, rejected and abandoned outcomes
  on `refs/fgos/`.
- The runner's refusal of a merge that deletes a conflicted file: a row was asked for (event `d1834d0232a8d11d`).
- The land kept this plan's worktree (`resource-recovery-required`) and branch (`branch-in-use`).
- The old branch `261224-0020-fast-p-fkbm6ao62y/plan` and its worktree are unmerged and stay.
- The case `wf-run-1798096110421-6143f953` is open; the keeper closes the cases of done plans.

Frame used: 8 of 8 dispatches, 6 of them writing (3 per case, as approved).
