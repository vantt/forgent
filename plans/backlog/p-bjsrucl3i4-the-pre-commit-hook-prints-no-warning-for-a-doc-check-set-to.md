---
id: p-bjsrucl3i4
title: The pre-commit hook prints no warning for a doc check set to record, and no test asserts the warning
status: proposed
area: documentation
workType: task
created: 2027-01-02
createdBy: agent:claude-33tl@fg-server
---

# Why

The hook (.githooks/pre-commit, lines ~566-575) skips the findings of any check whose onFail is record and prints only the host's data.warnings. The fixture of the fix p-ugay7ocubn (landed 9a17100e7f) sets warnings: [], so nothing tests that a recorded finding reaches the person as a warning. The row behind that fix says the finding is still printed as a warning; that holds only if the host puts recorded findings into data.warnings, which the reviewer in the earlier session did not verify.

# Done when

A commit that triggers a record-kind check shows its finding as a warning on stderr, or the row text is corrected to say it is only kept in the host record; one test owns whichever behaviour is chosen.

# Notes

Evidence: transcript 62446e89 (review of 9a17100e7f), reading of .githooks/pre-commit. Not verified: what the host returns in data.warnings for a record check (not run in this session).
