---
id: p-aq3eeqr7wp
title: Convention holds other components' logic in code, has a broken backlog kind, unread fields and rules that consumers bypass
status: proposed
area: convention
workType: task
source:
  - discussion:ds-v34ufhmqlk
created: 2026-12-27
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The owner's boundary: convention never understands another part's logic; it holds only a classification and the additional properties of a convention. An audit on 2026-12-27 at HEAD 0c55bcfe79 found the component drifting from that. (1) packages/convention/rust/src/operations.rs hardcodes backlog and discussion id shapes (lines 111, 119), accepts only two exact template strings (635, 649) so editing the data does not change behaviour, parses legacy work-item ids (667) and hardcodes kind report for wrong-location (547). (2) `fgos convention name --kind backlog` answers invalid-kind: the alias in operations.rs:138-145 never runs because by_kind(backlog) hits the document rule doc-backlog-1. Reproduced on the activated release. (3) Consumers bypass it: copies of the id rules in apps/fgos/src/wiring/portfolio.rs, supervision.rs and head_relay.rs, two diverging definitions of backlog-id (identifier in the rules file and is_valid_backlog_id), about 168 lines (upper bound) with literal plans/ or DISCUSSION.md paths, and hosts.rs:58-75 asks for a fake report path only to learn whether a plan directory name is valid. (4) requiredMetadataFields has no reader; roots, posture and scope are unread on many rules. (5) Rules about the fgOS repository's own files ship to every project although spec section 3.3 says they do not; the spec also lists 5 name kinds where there are 7.

# Done when

The backlog kind answers a name or is removed with its callers. No id shape or per-kind branch of another component is hardcoded in convention code: the data drives it or the logic moves to its owner. Backlog and discussion ids have one definition and the copies ask it. Fields nobody reads are removed with the loader and contract updated. A public check of a plan directory name replaces the fake report call. The spec matches the code, including which rules ship to other projects.

# Notes

Full audit with file:line evidence and what was not checked: plans/reports/research-261227-1449-convention-data-audit.md (untracked, main checkout of fg-server2). Not checked by the audit: no build or test run; CLI trials used the activated release. Open questions for the owner: is `fgos convention` an API for other projects; should the plan rule check directory names or only generate them. Order: the fixed runtime-data section added for p-4rx4bdlmka comes first and must not add to these faults. Cleanup only, no new mechanism, per RUL104 (make what exists better, not bigger).
