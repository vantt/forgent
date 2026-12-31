# Closing report: locate marks registered units

The plan is delivered: `fgos doc locate` now says for every place whether the knowledge registry holds the page, and the retrospective writer is asked for a
slip only on such a page. It landed on main as `c67b870fee` on 2026-12-30.

## Criteria

| # | mark | result | evidence |
|---|---|---|---|
| 1 | core | met | `registration` on each candidate and mention, three words, shown in the text form; tests in `packages/documentation/rust/src/locate.rs` and `apps/fgos/src/wiring/doc_locate.rs` |
| 2 | core | met | `a_page_locate_marks_registered_is_attested_and_one_it_marks_unregistered_is_refused` in `apps/fgos/tests/knowledge_verbs.rs` runs both verbs over one registry |
| 3 | core | met | the text checks of phase 1 exit 0 on the plan branch; a reviewer and a red-team reader found the same three cases in the three texts |
| 4 | core, live-proof: lead | follow-up | `p-frl6p3k3yq`, due 2027-01-01 13:00 +07 |
| 5 | debt-ok | open debt | only the side without the change is measured, median 1.68 s (`locate-timing.md`); `p-6kxvo44tjb`, due 2027-01-01 13:00 +07 |

The due instant assumes a release soon; if none carries the change by then, it moves to 24 hours after the activation.

## Proof before the land

`fgos coding verify --base main` passed on commit `7cb0a919a3` (tree `34b34027dd`): plan-contract, authority, fmt, citations and tests, with no red at all, in 53
minutes. The test selection includes `help-routes.test.mjs`, which the worker could not run. Main had moved by two backlog commits that touch none of the plan's files.

## How it went

- The first run of phase 1 settled failed: the host's test run was cut at 35 minutes on a cold build, and the review asked for the checks the sandbox refuses.
  The review found one defect in the content: two summary sentences still promised an evidence line for every claim. A second unit fixed those and two more of the same kind; both of its
  reviewers passed it.
- The first land failed because github.com did not resolve; the second passed.
- Skipped: the push of the plan branch, which `fgos plan-branch-push` refuses from this session, and the separate gate of the phase case, since the verify
  of the plan branch ran the same command on the same content.

## Lesson

When a rule changes from "always" to "it depends", search each text whole for its summary sentences too. The table was right while the opening sentences still said the old rule.

## Not checked

Whether a caged writer can read the registry. If it cannot, its marks say `unknown` and the lead's check before the land decides.

## The checkpoint after the close

The plan's recorded status is `done`, but `fgos backlog checkpoint` was refused once with `checkpoint-row-invalid` (`drift-done-item-plan-running`): `plan.md` still
renders `running`, and only the checkpoint changes that. This is the known fault `p-zmt4sl2wmt`. The supervisor was told; until it is cleared, `plan.md` and the row
`p-nqu7y7rr3j` read as open, and the two new rows are not on main.
