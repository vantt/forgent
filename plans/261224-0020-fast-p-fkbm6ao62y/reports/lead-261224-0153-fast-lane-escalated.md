# Lead report: the journal drain fix is ready but leaves the fast lane (p-fkbm6ao62y)

**Outcome.** Nothing was landed. The change is written, reviewed and green in the Git crate. The branch conflicts with main on one line of the generated mutation census, and the plan's three writing runs are spent, so it cannot be refreshed inside the fast lane.

## What is left to do

1. In the worktree, merge or rebase onto main. The one conflict is `payloadDigest` in `packages/git/contracts/mutation-census.v1.json`: take main's copy.
2. Run `verify.regenerate.run` and commit the census.
3. Run the pre-land verification on the new tip, then `fgos land 261224-0020-fast-p-fkbm6ao62y/plan`.

No design or code decision is open.

## Where the work is

- Worktree `/home/vantt/projects/forgent-worktrees/261224-0020-fast-p-fkbm6ao62y-plan`, branch `261224-0020-fast-p-fkbm6ao62y/plan`, tip `292f77d547`, clean. Do not remove it.
- Case `wf-run-1798046592155-c8388755` is still open, with no writing run left.
- The conflict came from `5b8ce5520d` (plan `261224-0033-fast-p-cdrhrfqyco`), which landed while the last writing run was going.
- Plan `261224-0022-fast-p-phiba5v2o4` also changes `docs/platform/git/spec.md`; if it lands first, that is a real overlap.

## Cause and change

The drain took a transfer chain under `refs/fgos/` only at `PinReleased`, a phase no transfer reaches, so about 2,850 finished `claim-*` chains stayed. Now a transfer drains once its outcome is recorded and known, on every ref. The exception is a chain Publication owns (a `remote-*` id under `refs/fgos/`): Publication compacts it itself, and draining it would race that. The first design had that race; the second plan validation found it by reading the code.

## Criteria

1. Not met on main. Already true before this plan: 0 pending operations, and a ledger 278 days from its bound. The remaining part, finished transfers not accumulating, is proven on the branch by `compaction_drains_settled_transfer_chains_and_keeps_an_interrupted_one_recoverable`. The live journal still holds the old chains until a release carries the change.
2. Not met: the pre-land verification is incomplete, see below.

## Evidence

| Check | Tip | Result |
|---|---|---|
| `cargo test -p fgos-git` | `292f77d547` | pass, 0 failed |
| Plan contract, authority, formatting, citations | `292f77d547` | pass |
| `cargo test -p fgos --bin fgos`, in the lead's sandbox | `6c8ed34f2b` | 12 failed, 795 passed; the same 12 fail on main `7976f7dd46` |
| Owning test fails on the old rule | first commit | the implementer's claim; the reviewer agrees from the code |
| Independent review | `6c8ed34f2b` | no blocking finding; its last request is in `292f77d547`, checked by the lead's reading only |
| `cargo test --workspace`, by the harness in the sandbox | every writing run | failed; it names no test in its finding |

**Not run:** the 103 Node test files `fgos coding test plan` selects, and the other Rust crates it names. `fgos coding verify` has no grant for a lead (plan `261223-2330-lead-verify-ticket`), so no evidence file exists. `workflow gate` was not run, because the case never reached `child-verified`.

## Follow-up

- `p-42y2bz3c6r`: after this lands, each drained `claim-*` chain leaves a ledger entry for 30 days, a projected 86,000 entries against a warning at 100,000. Shortening it changes an owner decision.
- Of the 12 failures above, 8 match `p-o6jwhzcwkp`. Three in `wiring::mailbox_identity` and one in `wiring::execution_routes` are not in that row; their cause was not looked into beyond the messages.
- Findings and how each was settled: [phase file](../phase-01-fast-lane.md).
