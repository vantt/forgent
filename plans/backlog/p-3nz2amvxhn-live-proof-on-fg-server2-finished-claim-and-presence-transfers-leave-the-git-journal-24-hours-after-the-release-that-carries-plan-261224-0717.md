---
id: p-3nz2amvxhn
title: "Live proof on fg-server2: finished claim and presence transfers leave the Git journal, 24 hours after the release that carries plan 261224-0717"
status: proposed
area: git
workType: task
dependsOn:
  - p-ipwtb5tbz7
notBefore: 2027-01-05T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-24
createdBy: supervisor:fgos-6xj5@fg-server
---

# Why

Criterion 4 of plan 261224-0717-git-journal-drains-finished-transfers can be proved only on an activated release. The plan is done and its code is on main as b86e8e2957. Without a row the proof would be dropped.

# Done when

On fg-server2, 24 hours after the release that carries b86e8e2957 is activated, the git-operation-journal check of fgos doctor --json shows retainedChains below 800, and pendingCount 0 in at least one of three reads a minute apart. The numbers are recorded on this row.

# Notes

Owner: supervisor. The release is not activated yet, so the not-before instant is set when it is. Source: plans/261224-0717-git-journal-drains-finished-transfers/reports/lead-261224-2335-closing-report.md.

Measured 2026-12-27 on fg-server2 by head:supervisor-forgent, release 9ec79683 (source 3a9febe659, activated 2026-12-26T15:03Z, more than 24 hours before): 16:41Z retainedChains 211, pendingCount 3; 16:42Z the doctor read gave no readable answer; 16:43Z retainedChains 216, pendingCount 4. retainedChains is under 800. pendingCount 0 was not seen, so the row is not met yet. The oldest unresolved operation is f937759f-07bb-48b2-96f6-d7195cbe38f8, from 2026-12-24T12:29Z.
Measured 2026-12-28 on fg-server2 by head:supervisor-forgent, three doctor reads, release 40759624 (source 6001416818): 02:14:41Z retainedChains 277, pendingCount 3; 02:15:55Z 287 and 4; 02:17:14Z 191 and 3. retainedChains is under 800 again; pendingCount 0 was not seen while a lead was at work. The oldest unresolved operation is still f937759f-07bb-48b2-96f6-d7195cbe38f8, so the row is not met.
Measured again 2026-12-28 on fg-server2 by head:supervisor-forgent, three doctor reads started a minute apart, release 3b0b59ed (source 227c440776, activated 06:28:14Z the same day; earlier activated releases already carried the fix): 06:31:41Z retainedChains 243, pendingCount 4; 06:32:41Z 247 and 3; 06:33:41Z 250 and 3. retainedChains is under 800; pendingCount 0 was not seen, so the row is not met. The oldest unresolved operation is still f937759f-07bb-48b2-96f6-d7195cbe38f8 (2026-12-24T12:29Z), the same in every measurement since 2026-12-27; find out why it stays before measuring again.
Measured 2026-12-29 on fg-server2 by head:supervisor-forgent, release c1709303 (activated 2026-12-28T18:26Z): 02:03Z retainedChains 211, pendingCount 3; 02:04:26Z 212 and 3; 02:04:56Z 214 and 3. retainedChains is under 800. Why pendingCount never reaches 0: all three pending operations are of kind Sync (80e9a88f-6f28-4f16-91c1-34488ffe3ed2, 92d5db60-eb2f-49fa-8c12-c15abee8d2b9, f937759f-07bb-48b2-96f6-d7195cbe38f8), and fgos git recover does not cover Sync (p-ipwtb5tbz7). None is a claim or presence transfer. Measuring again before p-ipwtb5tbz7 is fixed will give the same answer.
