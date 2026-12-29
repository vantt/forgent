# Closing report: a land is refused while another origin branch of the same plan holds unlanded commits

The change is on main as `ba500e780b` (2026-12-26 04:08), landed from `land-refuses-second-plan-branch/p01c` at
`2ca13c234f`. The door refuses with it once a release that carries it is activated.

## Criteria

All five are met and on main. The named tests of criteria 1 to 3 ran on the host in the closing gate.

| # | evidence |
|---|---|
| 1, 2 | the two named tests in `packages/land/rust/tests/land.rs` |
| 3 | `a_plan_branch_land_names_the_other_origin_branch_of_its_plan`, reported `ok` in the gate log (it skips itself inside a sandbox) |
| 4 | `docs/platform/land/spec.md`, `domains/coding/AGENTS.md`; the lead's instruction is in `land-refusals.md` of `fgos-coding-delivering`, because `core/skills/fgos-lead/SKILL.md` was moved there |
| 5 | decision history of `docs/platform/land/spec.md`, naming `p-hpxdx4w2rf` |

## Checks on `2ca13c234f`

- **Closing gate** (`c-22972-1798225781657`): green, `noNewRed` true.
- **`fgos coding verify`** (`c-22990-1798225781920`): **red**, and landed with that known. Plan contract, authority,
  format and citations passed; `tests` failed. The same commit passed the same tests in the gate, which builds a fresh checkout.

| red in verify | cause | owner |
|---|---|---|
| `backlog_add` (1), `questions_head` (up to 2), `supervision_verbs` (1) | the step's temp directory makes a path or title too long | `p-z2tm25dzm5`, `p-phzosj6tal` |
| `fgos-mailbox` `nudge` (2) | same cause, socket path too long; in no row yet | reported to the supervisor |
| 8 Node tests | a leftover binary in the worktree, built during the open merge, held a manifest with conflict markers | `p-7eksvudkbk` family, recorded as friction |

## Review

An independent review passed `1eb4db2dc9` by reading. The last merge got no verdict from either reviewer seat. The lead
compared the branch's change before and after it: identical except one sentence of the `land` help text, joined to
main's new wording. No other agent reviewed that sentence.

## Runs

Approval `q-s5txswhcd3` allowed 5 runs, 3 writing. All were used. One writing run was refused before a worker started
(a leftover skip-worktree file blocked the merge) and still counted.

## Left behind

- A branch with a name outside the convention is not seen, as approved in `q-2tmb4tsbdu`.
- The check fetches a sibling `<slug>/plan` branch, which moves the tracking ref `fgos plan-branch-push` uses as its
  lease. Kept as in the approved design.
- `p-oilzfynt3u`: the land spec still describes a tracking-ref refresh that main removed earlier. Not from this plan.
- Open cases, for the keeper to close: `wf-run-1798207818689-7fcd9888`, `wf-run-1798171660141-1a449395`,
  `wf-run-1798171095413-a3648ebc`, `wf-run-1798101753889-d83177c8`.
- Worktrees `-p01`, `-p01b`, `-p01c`, `-plan`: every branch tip is on main. `-p01` is dirty (916 status entries, staged
  deletions seen earlier, cause unknown), so nobody deletes it unread.
