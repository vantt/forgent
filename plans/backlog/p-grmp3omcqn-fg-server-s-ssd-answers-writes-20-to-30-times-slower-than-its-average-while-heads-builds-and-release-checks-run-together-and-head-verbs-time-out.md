---
id: p-grmp3omcqn
title: fg-server's SSD answers writes 20 to 30 times slower than its average while heads, builds and release checks run together, and head verbs time out
status: proposed
area: supervision
workType: bug
created: 2026-12-31
createdBy: supervisor:fgos-excr@fg-server
---

# Why

On 2026-12-31 around 16:15 to 16:30 (+07) the system disk of fg-server (Samsung SSD 980 500GB, 92% full, 36 GB free) was the bottleneck, not CPU or memory. Head verbs answered busy or verb-timeout: fgos questions ask and cancel for head:shaper-p-hhswbrlecm, fgos supervisor plans for the supervisor. Release checks on the same machine failed all day on tests that hit time limits. Each symptom has its own row, but no row records the shared machine condition, so each is studied alone.

# Done when

The cause of the slow writes on fg-server is named with a measurement (which work writes, or the drive's own state), and either the write latency under the usual load of heads plus one release check is back near its average, or a row or an owner question names what to change.

# Notes

Measured from /proc: 15 s sample, 618 reads/s and 423 writes/s, average read 20 ms, average write 25 ms, 91% busy; a later 20 s sample, 3171 reads/s and 259 writes/s, read 1.5 ms, write 33.9 ms, 74% busy. Average since boot (70 days): read 1.4 ms, write 1.2 ms. IO pressure full avg60 67.7%, avg300 61.6%, while CPU pressure was 0.02% and memory pressure 0.06%. Drive temperature 59.9 C.

Running at that time: a test map refresh (fgos-coding test refresh with run-tests.mjs), cargo builds for the lead of 261231-1228-backlog-view-off-main, a land, a keeper pass, a watcher tick and a scheduler pulse. Which of them causes the writes was not measured: a confined head cannot read the I/O counters of processes outside its cage. That the drive is slow because it is nearly full is a guess; its SMART data was not read.

Link to the red tests is likely, not proven. Release runs keeper-release-1798705442291 (commit 0426a768fe) and keeper-release-1798706933578 (commit d7b984da4c) both failed on the E3 census (ETIMEDOUT), dev-host tests and test/rust-host/fgctl-store-conversion.test.mjs (killed at the 600 s limit): rows p-hmx2bqbepf and p-eylbr3t7hn. Both also failed the fgctl init test 'main checkout held through the kernel lock refuses init' (exit 0 where a refusal was expected, no time limit in the message; 218 s in the second run): row p-5uaobb2x6o, whose cause may be separate. Repeated red releases add to the load: p-hlugodzica.
