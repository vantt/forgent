---
id: p-qe625r5p53
title: The write-check record keeps no returned paths, so a would-be return cannot be marked right or wrong without rebuilding the search
status: proposed
area: documentation
workType: task
created: 2027-01-02
createdBy: agent:claude-33tl@fg-server
---

# Why

In the measurement of the doc write checks (search-again and near-copy, both kept at record) the reader found the record carries only outcome counts: 12 of the search-again and 18 of the near-copy outcomes are not-judged, and nothing stored says which paths the check would have returned. A reviewer has to rebuild the search to judge them, which blocks setting thresholds for return (criterion 25 named as debt). The same measurement also counts manual and duplicate records, so it is skewed: one 67-word change is counted 7 times. Both faults make the measurement untrustworthy, and until it is trustworthy both checks stay at record.

# Done when

Each write-check record carries the first 3 returned paths (or the row records why not), and a later reading can mark a would-be return right or wrong from the record alone. The measurement drops manual and duplicate records and counts each distinct change once.

# Notes

Evidence: transcript 62446e89, subagent measurement report and the closing report of the write-door phase. The same report raised the second fault (manual and duplicate records); the owner decided on 2027-01-02 to keep both in this one row. Records written before the fix will still lack paths, so the measurement counts from the fix on. The record file and the code that writes it were not located in this session.
