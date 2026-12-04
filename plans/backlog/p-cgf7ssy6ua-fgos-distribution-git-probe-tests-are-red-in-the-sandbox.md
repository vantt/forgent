---
id: p-cgf7ssy6ua
title: "The git-probe tests of `fgos-distribution` are red inside the confined sandbox and have no owning plan (tests, priority high; source: closing note of plan 261121-2110-component-authority-doors)"
status: done
priority: P1
area: packaging-distribution
created: 2026-11-24
---

# Why

The doors plan's lead found the `fgos-distribution` git-probe tests red on an unchanged base when run from a confined seat, and left them open outside the plan. It is not proven whether they are red on a clean unconfined checkout; the triage report `plans/reports/triage-261124-0200-main-red-triage.md` does not list them.

# Done when

The cause is proven (sandbox only, or real) and either the tests are green wherever they must run, or the row records that they only need an unconfined run.

# Notes

Closed by plan 261204-0915-tier-9-surface phase 13: the unconfined full gate fgos release check (ticket c-76478-1796396513157, tip fd4e938b6d, 2026-12-04) ran the fgos-distribution lib tests green, 258 passed, 0 failed, including the git-probe tests git_gate::tests::predecessor_scan_reads_the_program_from_the_exact_argv_not_the_joined_text, git_gate::tests::predecessor_scan_refuses_unavailable_incomplete_and_names_live_writer, git_gate::tests::rollback_refuses_pending_or_corrupt_wal_and_accepts_terminal_records, git_gate::tests::non_git_non_wal_admission_needs_no_git_or_state_root, init::tests::holder_lock_gate_passes_on_a_local_mount_with_the_real_git and init::tests::holder_lock_gate_drains_a_borrowed_git_background_gc. They are red only from a confined seat; they need an unconfined run, which the release check is.

