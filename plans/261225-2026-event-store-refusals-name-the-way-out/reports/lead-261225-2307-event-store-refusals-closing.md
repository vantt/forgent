# Closing report: the event store's fetch-mapping refusals say how to get out

The change is on main: commits d031dbe4d2 and 452f863fec, landed as 7a3137312c. The three refusal texts are constants
of `packages/event-store/rust/src/refspec.rs`, and the doctor row prints the same constants. No code, check order or
repair decision changed.

## Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| 1. Both `event-store-refspec-missing` refusals name `fgos doctor --fix` | met | `cargo test -p fgos-event-store offline_sync`: 5 passed, run by the producer and again by the reviewer (unit-run-1798211074562-add7e366) |
| 2. The changed-URL refusal says who decides, where both URLs are and how to go back; it prints no URL | met | same run; the test also sets the remote back and syncs |
| 3. Doctor and the store share one text | met | `cargo test -p fgos --bin fgos doctor::git`: 41 passed in the same two runs; `git.rs` holds no copy |
| 4. The never-approve tests stay, none loosened | met | the diff removes no line from the tests of `git.rs` |

Closing gate: `fgos release check` on 452f863fec was green with no new red (ticket c-7409-1798211336506: node tests,
Rust tests, authority, format). The plan-contract and citation checks were run by hand and passed.

## Review findings

- Accepted: after `origin` is removed and added again with a new URL, the "missing" texts pointed at a fix that refuses
  that URL. Both texts now say so; the recheck by another provider passed.
- Deferred: old approvals that name different URLs have no recorded URL to set back. `p-akhcma4lxw` holds it, as planned.
- Rejected: "the change was committed although the brief said not to". The runner makes that commit.

## Deviations

- **Both writing units are recorded as failed.** Their openai red-team seat hit its usage limit and gave no verdict.
  Each also had a red unit verify; the names shown are the two `pack_release` tests of `p-zplw3k6ip3`. The closing gate
  passed them.
- **The adversarial review of the first commit ran on claude**, the family that wrote the change, because deepseek was
  at its quota too. The second commit had one reviewer, grok.
- **Case wf-run-1798208014232-6e21c4e9 is still open.** Its `child-verified` milestone was never reached, because of
  the failed units.
- **`fgos coding verify` left no evidence.** I started the wording fix while it ran, so the tree moved. It was already red
  on the eight socket-path tests of `p-hhhbys4pzz`; the closing gate passed those too.
- **The branch was not rebased before the land.** Main had moved outside this plan's code, in one unrelated code commit
  and in plan and backlog files. The merged tree itself was not tested.

## Left behind

New row: `p-zplw3k6ip3`. The worktree `261225-2026-event-store-refusals-name-the-way-out-plan` and its branch stay for the
keeper. No debt. Nothing was tried on macOS or Windows.
