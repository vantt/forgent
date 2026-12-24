---
id: ds-qhx7u527tb
title: "Discovery: An rc is never published on GitHub since rc.21: macOS doctor Git tests, Windows jobs and one timing-flaky containment test keep the tag workflow red"
status: settled
source:
  - p-ef3z4balgk
created: 2026-12-24
case: wf-run-1798107464150-4c734123
---

# Discovery: An rc is never published on GitHub since rc.21: macOS doctor Git tests, Windows jobs and one timing-flaky containment test keep the tag workflow red

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The request is unambiguous and partly overtaken. Publishing works again according to repository records: rc.48, rc.49, rc.52 and rc.53 are recorded as GitHub releases, and rc.52 carries Linux and Windows archives (GitHub was not queried here). What remains is the containment test: commit 3cf60fc199 (2026-12-16) removed its screen-versus-deadline race, but the waits are still time-bounded and no record of 20 consecutive passes on the CI Linux runner was found. Run that proof, and change the test only if it fails. The draft plan 261224-1655-close-fixed-trunk-red-rows lists this row for closing with release evidence only.

## 4. Quyết định đã chốt

**D1**

> Publish clause: treat as met by the published releases; the macOS archive is not part of this row and is carried by p-lksoyftbh3.

**D2**

> Do not reopen the choice between fixing the macOS and Windows jobs and unblocking publish: since 8ad460b78c the macOS leg is required, and release.yml makes the Windows and macOS legs decide like Linux jobs.

**D3**

> Containment clause: still open until 20 consecutive passes on the CI Linux runner are shown or the test's wait is made deterministic.

## Hand-off

**Outcome (the item as written)**

> An rc is never published on GitHub since rc.21: macOS doctor Git tests, Windows jobs and one timing-flaky containment test keep the tag workflow red
> 
> 
> # Why
> 
> The newest published GitHub release is v0.2.0-rc.21 (2026-12-10); rc.22 to rc.31 were tagged but the publish job was skipped because cross-os jobs were red. On rc.31 the Linux deciding jobs were green. macOS (cross-os macos-latest) fails tests in apps/fgos/src/wiring/doctor/git.rs: the_compatibility_row_keeps_its_facts_under_detail_so_its_message_stays_one_sentence, a_group_writable_driver_directory_fails_the_compatibility_row_naming_the_fix_and_the_fix_repairs_it, reserved_legacy_mirror_refs_are_named_by_the_repository_config_row, the_git_half_of_the_floor_row_passes_where_git_is_available_and_starts_no_node. Windows fails cross-os cargo test, the distribution crate focused tests, windows git custody and the PowerShell 5.1 external consumer proof. On main at 2e882e7999 (run 49543390210) the process-containment workflow is red on all three systems; on Linux the only failure is fgos-run-supervisor test supervise_terminal_fake_herdr::a_deadline_stop_names_a_provider_stop_on_the_screen_and_keeps_the_timeout_outcome (timed out waiting for 2 things typed at the pane), which passed 3 of 3 local runs on main 658440f00c and whose code that commit did not change, so it is read as timing-flaky, not bisected. Machines can only upgrade from a published asset, so an unpublished rc forces a local build on every machine.
> 
> # Done when
> 
> A tagged rc publishes its GitHub release again: either the macOS doctor Git tests and the Windows jobs pass, or publish no longer waits on the non-blocking platform stage (the intent of done row p-jiiyn2oteu); and the containment test above passes 20 runs in a row on the CI Linux runner or has its wait made deterministic.
> 
> # Notes
> 
> Panic messages of the macOS tests were not read; cause unknown (Git on macOS or temp directory are guesses). Owner told an earlier supervisor session to skip Windows; it is listed here only as a fact of why publish is skipped. Evidence: gh run view 49543390210, 49543390218, 49543390596.

**Verify command**

> for i in $(seq 1 20); do cargo test --locked -p fgos-run-supervisor a_deadline_stop_names_a_provider_stop_on_the_screen || exit 1; done

**Evidence**

> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:74 - 'rc.48, rc.49, rc.52 and rc.53 are on GitHub releases' is the only evidence listed for p-ef3z4balgk (untracked draft plan)
> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:75 - rc.52 release run 50890181702 green; the rc.53 run is red at publish because no macOS runner was available
> plans/backlog/p-lksoyftbh3-release-ships-a-macos-fgos-and-fgctl-asset-next-to-the-linux-and-windows-ones.md:13 - v0.2.0-rc.52 is on GitHub with Linux and Windows archives and no macOS archive
> .github/workflows/release.yml:53 - the Windows and macOS legs and the Windows asset jobs decide like a Linux job
> .github/workflows/process-containment.yml:35 - Windows and macOS containment legs are continue-on-error; Linux blocks
> packages/run-supervisor/rust/tests/supervise_terminal_fake_herdr.rs:607 - soft deadline is now 12000 ms (was 6000) and the screen is set before start (commit 3cf60fc199)
> packages/run-supervisor/rust/tests/supervise_terminal_fake_herdr.rs:117 - the failing wait, 2 things typed at the pane, is still bounded by STEP (40 s, line 17)
> .github/workflows/stress.yml:27 - the stress workflow repeats the npm suite only, so it does not repeat this Rust test

Source: p-ef3z4balgk

discussion: settled
