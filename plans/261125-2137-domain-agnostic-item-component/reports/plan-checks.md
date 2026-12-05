# Plan checks (rewrite of 2026-12-05, set A of ds-3in4yb5thk)

- `node scripts/plan-contract-check.mjs --plan plans/261125-2137-domain-agnostic-item-component`: ok, no error, no warning.
- `fgos resource-check --plan plans/261125-2137-domain-agnostic-item-component --json`: verdict `accept`, no cycle, no
  dangling dependency. Layers equal the plan's waves: {1,2,3}, {4}, {5}, {6,7}, {8}, {9,10,11,12}, {13,15}, {14}, {16}.
  Every reported collision is between phases on different layers (1/14, 2/11, 3/10, 4/12, 8/9, 13/14, 13/16, 14/15,
  14/16), so no two phases of one wave share a path.
- `fgos dispatch decide --for impact-analysis`: `in-process`, GitNexus present, not stale.
- Owner question filed: q-2ce655f3sc (head grants for the new `fgos backlog` verbs), blocks phase 11 only.
- 2026-12-05 21:15: owner answered q-2ce655f3sc with A (grant at head level); written into phase 11 and plan.md, phase 11
  unparked, plan set `ready`.
