---
id: p-klgyks5wpt
title: "Flaky test: the land crash matrix fails under load when git checkout in its own fixture fails, with an empty error"
status: proposed
area: verification
workType: bug
created: 2026-12-29
createdBy: lead:fgos-rgyy@fg-server2
---

# Why

land_crash_matrix::sigkill_at_every_acknowledged_wal_pin_cas_checkout_and_receipt_boundary failed once in a host verify on fg-server2 on 2026-12-30 (ticket c-143882-1798567385677) and passed when its target ran again alone. The verify labelled it introduced, so a lead must explain it by hand. The branch under test changes nothing in packages/git.

# Done when

The cause of the failed git checkout -q trunk is named with evidence, the test passes repeatedly on a loaded machine and still kills at the same boundaries, and a failing git command of the fixture prints its exit status or signal.

# Notes

Panic at packages/git/rust/tests/support/land.rs:23, message ["checkout", "-q", "trunk"] followed by empty stderr, inside support/in_parallel.rs:8; the run printed 59 deterministic SIGKILL points. Empty stderr means the message does not say why git ended. Load as the cause is a guess, from the green second run.
