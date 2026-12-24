---
id: p-ef3z4balgk
title: "An rc is never published on GitHub since rc.21: macOS doctor Git tests, Windows jobs and one timing-flaky containment test keep the tag workflow red"
status: done
statusC: done
priority: P2
area: packaging-distribution
workType: task
goal: p-tspf3xe4qr
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-cg4y@fg-server2
---

# Why

The newest published GitHub release is v0.2.0-rc.21 (2026-12-10); rc.22 to rc.31 were tagged but the publish job was skipped because cross-os jobs were red. On rc.31 the Linux deciding jobs were green. macOS (cross-os macos-latest) fails tests in apps/fgos/src/wiring/doctor/git.rs: the_compatibility_row_keeps_its_facts_under_detail_so_its_message_stays_one_sentence, a_group_writable_driver_directory_fails_the_compatibility_row_naming_the_fix_and_the_fix_repairs_it, reserved_legacy_mirror_refs_are_named_by_the_repository_config_row, the_git_half_of_the_floor_row_passes_where_git_is_available_and_starts_no_node. Windows fails cross-os cargo test, the distribution crate focused tests, windows git custody and the PowerShell 5.1 external consumer proof. On main at 2e882e7999 (run 49543390210) the process-containment workflow is red on all three systems; on Linux the only failure is fgos-run-supervisor test supervise_terminal_fake_herdr::a_deadline_stop_names_a_provider_stop_on_the_screen_and_keeps_the_timeout_outcome (timed out waiting for 2 things typed at the pane), which passed 3 of 3 local runs on main 658440f00c and whose code that commit did not change, so it is read as timing-flaky, not bisected. Machines can only upgrade from a published asset, so an unpublished rc forces a local build on every machine.

# Done when

A tagged rc publishes its GitHub release again: either the macOS doctor Git tests and the Windows jobs pass, or publish no longer waits on the non-blocking platform stage (the intent of done row p-jiiyn2oteu); and the containment test above passes 20 runs in a row on the CI Linux runner or has its wait made deterministic.

# Notes

Panic messages of the macOS tests were not read; cause unknown (Git on macOS or temp directory are guesses). Owner told an earlier supervisor session to skip Windows; it is listed here only as a fact of why publish is skipped. Evidence: gh run view 49543390210, 49543390218, 49543390596.
