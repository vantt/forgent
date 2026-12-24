---
id: p-fvcfka7scy
title: Split the config files into a group users change often and a group of core operating settings that rarely change, all loaded and merged
status: proposed
area: config
workType: task
created: 2026-12-24
createdBy: shaper:fgos-bpbk@fg-server2
---

# Why

Owner, 2026-12-24 (chat of ds-dewrrfsb7k): "tách config thành 2 layer, một nhóm là user thường xuyên thay đổi, nhóm khác thì là cấu hình hoạt động của core, ít thay đổi. có thể tách thành nhiều cụm hơn, nhưng config là thứ overwrite tất cả, máy sẽ load tất cả, theo kiểu merge." Today the levels are split by scope only (standard in the release, then global ~/.fgos/config.yaml, then project .fgos/config.yaml; docs/platform/config/spec.md section 3), and each of the two editable levels is one file. Settings a person changes often therefore sit in the same file as the core's operating settings. Measured the same day on fg-server2: the project file of this repository is 594 lines over 14 sections, the global file 237 lines.

# Done when

1. Each config key belongs to one named group, at least two: changed often by the user, and core operation that rarely changes; the grouping is data in the schema or the standard files, not a list in code. 2. A person can open one small file that holds only the settings they change often. 3. fgOS loads every group file and merges them into one effective config; the merge order between groups and between the standard, global and project levels is stated in docs/platform/config/spec.md, and `fgos config explain <key>` names the file a value came from. 4. The user's config overrides everything beneath it, except keys the trust rules of the config spec keep machine-only. 5. Existing one-file configs keep working or are migrated by one door, with no value lost.

# Notes

Needs shaping first. Open: how many groups; one file per group or per section; whether the split applies to the global file, the project file or both; what happens when two group files at one level set the same key (refuse by name, or an order). Prior art to reuse: the standard is already one file per section (core/config-standard), the merge primitive and the scope annotations x-fgos-scope and x-fgos-merge exist, and the comment-preserving write door writes one file per transaction. Possible first users of the often-changed group: the list of commands a paired machine may send (plans/discussions/ds-dewrrfsb7k-fgosd-machine-process/DISCUSSION.md section 3), account pools stay in their own private file. Two groups must not let a committed project file widen a machine-only key.
