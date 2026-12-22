---
id: p-n42gaj6lc2
title: "Windows: a borrowed Git child sometimes ends with 'a borrowed stream stayed open after the job ended'"
status: proposed
priority: P2
area: holder-lock
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On windows-latest, about one run in one of the Event Store's 184 integration tests ends a seal, sync or legacy read with borrow-io-failed: a borrowed stream stayed open after the job ended (packages/holder-lock/rust/src/borrow_windows.rs, Capture::finish). A different test failed each time (offline_sync mail_body_refs, legacy_reader a_read_of_a_stream..., 2 of 3 full runs), the same test passes in the other runs, and the suite takes 270 to 370 seconds there. The product code returns RecoveryRequired to the caller, so a real seal or sync can fail the same way under load. Cause not yet found: either a reader thread starved past kill_wait_ms, or a process that left the job still holds the pipe.

# Done when

Ten consecutive windows-latest runs of cargo test -p fgos-event-store show no borrow-io-failed, and the cause is stated in the holder-lock spec.

# Notes

Raised by the windows-ci-green plan, Event Store phase. Runs 50663768128 and 50665149327 (scratch branch deleted).
