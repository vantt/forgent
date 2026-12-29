---
id: p-mem6ldwr2b
title: Two execution engine tests fail on the Windows CI cargo leg
status: done
statusC: done
area: runner
workType: bug
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

confinement::policy::resolver::linked_worktree_tests::only_a_linked_worktree_of_the_project_is_opened_and_its_git_file_and_fgos_stay_read_only and unit_run a_verify_command_reports_its_test_count_and_zero_tests_is_never_green failed on main head 470f7cedc2, so the Windows leg is still red.

# Done when

Both pass on the Windows CI leg without being weakened.

# Notes

Cause not proven. Possibly from the changes merged into the engine on 2026-12-26.
