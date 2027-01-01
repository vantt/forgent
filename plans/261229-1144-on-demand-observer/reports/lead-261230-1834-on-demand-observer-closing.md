# Closing report: the on-demand observer

The observer is on main since 2026-12-30, land commit `3596d69c6e`. Every core criterion that a merge can prove has evidence.
The live proof (criterion 9) and the token count (criterion 10) wait in `p-yi63xsazox`.

**It does not run yet.** It needs an activated release that carries the commit, and two commands only the owner can run (below).

## Evidence

The pre-land verify `fgos coding verify --base main` passed on `10063d2b1b` with no red check (ticket `c-80496-1798627221409`,
53 minutes). Main had moved by three commits when the branch landed, all under `plans/`, so it was not run again. The tests
named below were run once more after the land, on the branch tip, and passed.

| Criterion | Result | Evidence |
|---|---|---|
| 1 Nothing runs without an observer | met | the grep over the shipped config and Rust source finds only the seat preference and its comments; the clock's argv is `fgos mailbox send` |
| 2 Called again as long as it lives | met | `the_wake_lifetime_cap_does_not_apply_to_a_sender_with_no_head` (60 wakes at 900 s); scheduler tests green; the patch row has the fields of the job table contract (read, not run) |
| 3 A successor goes on in the same ledger | met | supervision definitions tests; skill section "Then the ledger" |
| 4 On disk before looking further | met | skill section "Write first, then find out"; phase 2 review |
| 5 Permissions | met | `the_observer_reads_screens_and_records_and_changes_nobodys_work`, permission tests 37 of 37 |
| 6 Report shape | met | `core/skills/fgos-observer/references/report-shape.md` |
| 7 Land first, then ask to be stopped | met | skill section "End" |
| 8 Core, no domain, no tool of one CLI | met | the criterion's grep prints nothing |
| 9 Live watch, and a second CLI | open, owner supervisor | `p-yi63xsazox`, due 2027-01-01T12:00Z; provisional: move it to 24 hours after the activation |
| 10 Tokens and wakes | open, debt | read in the same watch, same row |

## The owner's two commands

`observer-clock` is not in `fgos scheduler jobs`. Run both from the main checkout, outside a sandbox:

```
fgos config patch plans/261229-1144-on-demand-observer/observer-clock.patch.yaml --reason "wake the on-demand observer every 15 minutes"
fgos land --paths .fgos/config.yaml --message "chore(config): wake the on-demand observer every 15 minutes"
```

**Look first:** `.fgos/config.yaml` in the main checkout holds an uncommitted edit that is not this plan's. It removes
`mailbox.remote.bodyRef: true`, which the owner turned on for all three machines. Landing the file carries that removal along.
The patch's job list matched main's on 2026-12-30.

## What went wrong, and what it teaches

- **The first pre-land verify was red, and the branch was the cause.** The observer's `session write` deny row named no
  policy and fell back to `forward`; the router then sent every head's `session write` in the wrong frame. One line fixed it
  (`3f42fd3491`), written by the lead and reviewed by Gemini with no finding. The permission tests did not see it; the host's
  routing tests did. A change to the permission table needs those too.
- Phase 1's own test gate had been red with no test name kept in its log. The same fault is the likely cause; it was not proven.
- **The second verify stopped on red from main:** a backlog row cited discussion-local decision ids. The supervisor corrected it (`ddaf3edcf5`).

## Decisions and widens

- `q-2acj2wy24p`, answered Approve by the owner: the observer, besides the secretary, may sit on the pane that never asks for
  permission. `plan.md` does not list this question.
- Four paths joined the footprint through the widen door: `packages/config/rust/tests/golden_standard.rs`,
  `packages/config/rust/Cargo.toml`, `Cargo.lock` and `docs/platform/observe/spec.md`. The two manifest files also repair the
  crate's own tests, which did not compile alone on main.

## Known limits

- The Codex pane still asks for permission, so a watch there can stall.
- `packages/session-host/contracts/fleet-operations.v1.json` does not name the observer: other machines are a non-goal.
- `can-i` answers allow for a branch land the relay refuses, for observer and coach: `p-hi447c2jbi`. Nothing is let through.
- `npm run build:skills` could not run in the lead's cage. The generated skill copies were compared with their sources: they
  differ only by the generated header.

## Left over

- Worktree `261229-1144-on-demand-observer-p01`, branch `on-demand-observer/p01`: half set up, holds no work, only a generated
  edit of its cargo config. It is dirty, so the keeper leaves it.
- Branches `on-demand-observer/plan`, `/p01-r2` and `/p02` are merged; the keeper removes them. The worktrees of the last two are gone.
- The first cases of both phases (`wf-run-1798614935207-95397c9f`, `wf-run-1798615185242-7dd35892`) could not be closed from the
  lead's cage; the keeper closes the cases of a done plan.
- The plan branch was never pushed to origin: known defect `p-rpukmgbse6`. Main carries all of it.

## For the supervisor

Set `supervisor.maxLeads` back to 1 (`q-zyjkkxwsp4`), and check the hosts of the plans named under Owner questions in `plan.md`.

## Unresolved questions

None.
