# Verdict: rehearsal stage 3, run 2, 2027-01-02

**Passed.** No stop condition was met, so the branch may land after the merge with main and a green verify (`q-afhuv22au6`, first option).
Result: the stage 3 run 2 result report beside this one. Commit `2c1d073764`. The lead read `keep.log`, the ledger kept in
`.fgos/runtime/allocator/snapshots/`, the placement records and the claims on origin itself.

| Condition | Verdict | Evidence |
|---|---|---|
| One lead per tiny plan, on fg-server2 | met | one started entry and one claim id for each |
| One entry each, closed at its end | met; the result report left it open | entries `1.9/p-lfac2clw5z` and `1.30/p-y4b2b4ghha`, both `done`. The second plan was first listed as `1.14`, cancelled at 00:05 before it started, and listed again after the hold |
| No start under the hold | met by the result report | a slot was free from 00:40:32 to 00:56:13 and nothing started; lead 2 started at 00:58:03, after the release at 00:56:31 |
| Steps with a stop limit under 60 s | met | `park-lifted` 2.8 s, `claims-release` 14.6 s, `allocator` 49.0 s at most |
| Held plans started nowhere | met | no claim of them on origin |
| No work lost | no loss seen | not compared claim by claim |
| Nothing restarted on fg-server | **not shown** | the run changed nothing there, and nobody watched it |

`wake` (113.9 s at most, 8 runs over 60 s) and `disk` (102.5 s, 7 runs) went over 60 s; the owner exempted both for this run (`q-an22o72l6q`).

To carry into the closing report:

- The allocator step has little room left: 90 of about 470 runs took more than its 15 s target.
- One `claim-git-unavailable` (`resource-busy`) at 23:58 did not come back in the next run.
- A finished lead kept its slot until the secretary stopped it, 39 minutes for the first plan.
- Row `p-dlvkqdcqab` was opened: a ready plan whose row has no ceiling is not admitted.
