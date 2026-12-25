---
id: ds-tm4frxyb4t
title: "Discovery: `fgos friction --check` that names bad lines with file:line (observe, priority low); source: HARDEN plan review `plans/reports/review-261118-1850-harden-plan-review.md` Q2 (owner 2026-11-18: move the Additions to backlog); origin: root plan section \"Additions waiting for the owner\", found 2026-10-24"
status: settled
source:
  - p-opi2umm5iy
created: 2026-12-25
case: wf-run-1798159359630-d651fe0b
---

# Discovery: `fgos friction --check` that names bad lines with file:line (observe, priority low); source: HARDEN plan review `plans/reports/review-261118-1850-harden-plan-review.md` Q2 (owner 2026-11-18: move the Additions to backlog); origin: root plan section "Additions waiting for the owner", found 2026-10-24

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The requested behaviour is already in the repository as the subcommand `fgos friction check` (spelled as a subcommand, not the flag `--check`). A clean store answers ok with a usable count. Unusable lines fail the command with a non-zero exit and are named as file:line: reason, the first 50 and then a count of the rest, so an operator can find and repair them by hand. No code change is needed.

## 4. Quyết định đã chốt

**D1**

> Treat the item as already delivered; do not add a second `--check` spelling (design principle: one door).

**D2**

> Close the backlog row through a thin plan that cites it, not with wontfix and not as new implementation work (rule: work-item door).

## Hand-off

**Outcome (the item as written)**

> `fgos friction --check` that names bad lines with file:line (observe, priority low); source: HARDEN plan review `plans/reports/review-261118-1850-harden-plan-review.md` Q2 (owner 2026-11-18: move the Additions to backlog); origin: root plan section "Additions waiting for the owner", found 2026-10-24
> 
> 
> # Why
> 
> After a corrupt shard there is no tool to find the bad line; the eval store already lists invalid lines.
> 
> # Done when
> 
> An operator can find and repair the bad line by hand.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-observe check_passes_a_clean_store_and_fails_naming_each_unusable_line_with_file_line_and_reason

**Evidence**

> packages/observe/rust/src/friction_cli.rs:146 - `check` subcommand dispatches to friction::check
> packages/observe/rust/src/friction.rs:450-475 - check() succeeds on clean stores and otherwise returns friction-check-failed naming file:line: reason
> packages/observe/rust/src/friction.rs:479-536 - both the friction and records stores are scanned, including bad stamps and non-friction-record shapes
> packages/observe/rust/src/friction.rs:1988 - owning test covers the clean store and the file:line failure message (read, not run)
> packages/host-runtime/contracts/command-manifest.json:866-874 - `check` is declared for the host command, with the example `fgos friction check`
> CHANGELOG.md:478 - records `fgos friction check` as added
> docs/platform/observe/spec.md:37 - the area spec describes the behaviour; the shorter subcommand list at line 95 omits `check`

Source: p-opi2umm5iy

discussion: settled
