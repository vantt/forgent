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

In the measurement of the doc write checks (search-again and near-copy, both kept at record) the reader found the record carries only outcome counts: 12 of the search-again and 18 of the near-copy outcomes are not-judged, and nothing stored says which paths the check would have returned. A reviewer has to rebuild the search to judge them, which blocks setting thresholds for return (criterion 25 named as debt).

# Done when

Each write-check record carries the first 3 returned paths (or the row records why not), and a later reading can mark a would-be return right or wrong from the record alone.

# Notes

Evidence: transcript 62446e89, subagent measurement report and the closing report of the write-door phase. The same report raised a second, separate idea, that the measurement should drop manual and duplicate records (one 67-word change counted 7 times); the chat listed it as unopened and it is not part of this row. The record file and the code that writes it were not located in this session.
