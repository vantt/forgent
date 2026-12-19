# Phase 4 line counts

| File | Before | After |
|---|---|---|
| docs/platform/component-boundary.md | 1237 | 167 |
| docs/platform/architecture-map.md | 1263 | 556 |
| docs/platform/system-architecture/history/component-boundary-advisory-carriage.md (new) | - | 1095 |
| docs/platform/system-architecture/history/architecture-map-carriage.md (new) | - | 773 |

Deviations: the two generated registry blocks (components, contracts) are not duplicated in the architecture-map
snapshot (one placeholder line each) because `render` owns one copy, in architecture-map.md sections 6 and 7. The
hand-written slice tables (not in the model) stay live in section 6. Relative link destinations in the snapshots gained
`../../`; one Appendix B link points at the snapshot.
