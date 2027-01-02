---
id: p-cnhxve53hl
title: Guard the single open of a ledger entry with a test that counts opens
status: proposed
area: git
workType: task
discoveredFrom: p-5tprbf4be4
created: 2027-01-02
createdBy: lead:fgos-gsmf@fg-server
---

# Why

A status opens each ledger entry once, also when its operation directory was left behind. The landed test compares only the report with a plain scan, so a later change could bring the repeated opens back with every test green. A test that counts opens with inotify was written and passed (1 open; 3 with the reuse switched off), but it was finished in the review round and never committed, and the plan had no writing run left.

# Done when

The test archiving_leaves_an_entry_whose_operation_directory_still_exists_and_restore_never_hides_a_live_chain in packages/git/rust/src/wal.rs also asserts one open of the entry in a status reading on Linux, and it fails when the reuse is switched off.

# Notes

The finished change is plans/261224-0746-git-status-one-journal-scan/ledger-open-count-test.patch (35 lines, test code only), on top of fa42763252. It needs an independent review.
