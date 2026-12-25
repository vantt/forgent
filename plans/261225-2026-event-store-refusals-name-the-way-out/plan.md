---
contract: plan-v1
title: "The event store's fetch-mapping refusals say how to get out"
status: running
blockedBy: []
source:
  - plans/discussions/ds-vtd7ibasfm-discover-p-32aibvgmma/DISCUSSION.md
  - p-32aibvgmma
footprint:
  - packages/event-store/rust/src/refspec.rs
  - packages/event-store/rust/tests/offline_sync.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - docs/platform/event-store/spec.md
  - changelog.d/261225-2026-event-store-refusals-name-the-way-out.md
  - plans/261225-2026-event-store-refusals-name-the-way-out/**
lead: head:lead-forgent-261225-2026-event-764f2
host: fg-server2-jdp2bv
base: 5fb5eb4f4543aea4c74089ca974defbb949e6bdc
created: 2026-12-25
---

# The event store's fetch-mapping refusals say how to get out

Mode: small (1 flag: existing covered behavior). No smaller lane: the text has two homes in two crates and both change.

## Outcome

When the event store refuses because of its fetch-mapping record, the refusal says how to get out. A missing or
incomplete record, or a mapping missing from the Git config, names `fgos doctor --fix`, which repairs it. A changed
remote URL says that a person decides, where to see both URLs and how to go back. `fgos doctor --fix` still never
approves a changed URL. The store owns the three texts and the doctor row reuses them.

The discussion's hand-off was approved by the owner on 2026-12-24 (`q-umeeozwjst`), so D1, D2 and D3 are in force.

## Acceptance criteria

1. [core] Both `event-store-refspec-missing` refusals of `refspec::pinned_url` (record missing or incomplete; mapping
   missing from the Git config) name `fgos doctor --fix`, with one assertion per case:
   `cargo test -p fgos-event-store offline_sync`.
2. [core] The `event-store-remote-changed` refusal says that `fgos doctor --fix` does not approve a new URL, that
   `fgos events status` shows the recorded and the current URL, and that setting the remote back to the recorded URL
   clears it when the change was not intended. It names no command that does not exist and prints no URL. Asserted in
   the same test run as criterion 1.
3. [core] The doctor row `git-repository-config` and the store's refusals use the same text from one place: the three
   texts are constants of `packages/event-store/rust/src/refspec.rs`, `apps/fgos/src/wiring/doctor/git.rs` holds no copy,
   and the row's tests compare with the constants: `cargo test -p fgos --bin fgos doctor::git`.
4. [core] The existing doctor tests that a moved remote is never approved stay green and none of their assertions is
   removed or loosened (same command as criterion 3; `git diff <base> -- apps/fgos/src/wiring/doctor/git.rs`).

## Non-goals

- A verb that accepts a deliberate URL change (`p-idrdttjvvn`, D2). It will add its name to the remote-changed text.
- Any change to what `fgos doctor --fix` repairs or detects (D1), to `packages/git`, or to the result codes.
- The other `event-store-refspec-missing` refusals (`read.rs`, `legacy_import.rs`): they are about a legacy ref that was
  not fetched, not about the fetch-mapping record.
- The refusal for approvals nothing can order (`fetch-provenance-order-unknown`, code `event-store-io`): a Git cause
  passed through, not one of the three texts the owner approved. It has its own row, `p-akhcma4lxw`.

## Approach

`refspec.rs` gets three public text constants beside the function that refuses, and `pinned_url` uses them. The doctor
row builds its `<code>: <text>` lines from the store's `Error` (its `Display` is already `{code}: {detail}`), so the code
and the text both come from the store.

Rejected:

- Keep two copies and edit both: D3 forbids it, and it is how they would drift.
- Let doctor call `pinned_url` and print its error: doctor compares the URL before the mappings and the store does the
  reverse (discussion section 6), so the row would change which condition it reports.
- Put the texts in `packages/git`: the store refuses, Git only reports facts; the discussion excludes that package.

Prior art: the texts once named the repair and lost it because the fix did not cover these cases (row `p-32aibvgmma`);
commits `ad9d8ade44`, `d9b91e1f3d` and `8c42ce5389` made the fix cover them. Nothing new is needed but the wording.

| Risk | Level | What proves it |
|---|---|---|
| The text names a repair that does not repair | low | the doctor tests that record a missing approval again and reinstall missing mappings already exist and stay |
| A loosened never-approve test | low | criterion 4, read in the diff |
| Someone matches on the old wording | low | `rg` over packages, apps, core, domains, docs, scripts and test found only the two source files; codes are matched, not texts |

Impact-analysis: full posture (`fgos dispatch decide --for impact-analysis` answered `in-process`); the trace here is `rg`:
`pinned_url` has three production callers (`sync.rs`, `legacy_import.rs`, `apps/fgos/src/wiring/mailbox_body.rs`), all
of which pass the error on. None needs a change.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the three refusal texts as public constants of the store's `refspec` module | event-store | survivor: event-store; retired: the hand-kept copies in apps/fgos/src/wiring/doctor/git.rs |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Refusals name the way out](phase-01-refusals-name-the-way-out.md) | - | packages/event-store/rust/src/refspec.rs, packages/event-store/rust/tests/offline_sync.rs, apps/fgos/src/wiring/doctor/git.rs, docs/platform/event-store/spec.md, changelog.d/261225-2026-event-store-refusals-name-the-way-out.md | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase: the texts, their one other user and the proofs are a single small change, and splitting it would leave two copies in between.

## Owner questions

Only the approval of this plan, asked after the reality check.

## Reality check

Reader: a fresh general-purpose agent, 2026-12-25, that did not write the plan and was not given the planner's reasoning.
Worst case: someone follows the text, nothing changes and the same refusal returns; left only for old approvals that name different URLs. No path approves a changed URL. The plan has no formula or threshold. In this repository neither refusal fires today.
Not checked: no test was run, so the test steps are judged by reading; the states of findings 1 to 4 were read in the code, not reproduced; nothing was tried on macOS or Windows.

| finding | disposition |
|---|---|
| 1. With no remote the fix installs nothing, so "run the fix" alone is a dead end | accepted: both missing texts say the fix repairs the remote once it exists |
| 2. The fix covers only the configured remote, but `events sync --remote <other>` meets the same refusals | accepted: both missing texts name the configured remote (`eventStore.remote`) |
| 3. Doctor's warning about `origin` can point at a status that shows another remote | accepted: the changed-URL text names `--remote <name>` |
| 4. For old approvals that name different URLs, setting the remote back never clears the condition | deferred: `p-akhcma4lxw` holds the case; the risk above now says so plainly |
| 5. `git config --unset` fails on a key with several values | accepted: phase step 3 says `--unset-all` |
| 6. The doctor assertions cannot be seen red against the old texts as ordered | accepted: phase step 4 and Verify give an order that works |
| 7. The recorded URL is shown without credentials | accepted: added to the risks |
| 8. `docs/platform/git/spec.md` describes the same row and may need an edit | rejected: its lines 723 and 730 list conditions and fixes and stay true; the settled fact gets one home, the Event Store spec |

## Risks and rollback

- With approvals that predate Git's config sequence and name different URLs, doctor reports the changed URL, but
  `fgos events status` shows no recorded URL and setting the remote back never clears the condition. The doctor text
  cannot be followed there; nothing is approved. `p-akhcma4lxw` holds the case, and an accept verb (`p-idrdttjvvn`)
  would be its way out.
- `fgos events status` shows a URL without its credentials, so a person who sets an https remote back adds them again.
- A refused sync also keeps its text in `sync.json`, so the longer text appears there. It holds no URL.
- Rollback: revert the one commit. No stored format, code or repair changes.
