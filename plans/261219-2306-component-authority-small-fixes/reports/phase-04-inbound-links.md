# Phase 4 inbound links (component-boundary.md, architecture-map.md)

## Before the move (git grep of `file#anchor` links into either document, excluding plans/, archive/, docs/history/, logs, CHANGELOG, .jsonl)

```
docs/knowledge/decisions-index/decision-record.md:15 docs/platform/architecture-map.md#d-adr0010-bản-đồ-kiến-trúc-là-bản-chuẩn -> docs/platform/architecture-map.md
docs/platform/README.md:118 component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/README.md:152 architecture-map.md#9-luật-vận-hành-bản-đồ -> docs/platform/architecture-map.md
docs/platform/README.md:153 component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md
docs/platform/architecture-map.md:14 docs/platform/architecture-map.md#bản-đồ-kiến-trúc-fgos-một-khung-chính-hai-lớp-phủ-hai-sổ-đăng-ký -> docs/platform/architecture-map.md
docs/platform/architecture-map.md:1095 docs/platform/architecture-map.md#architecture-map -> docs/platform/architecture-map.md
docs/platform/architecture-map.md:1103 docs/platform/architecture-map.md#architecture-map -> docs/platform/architecture-map.md
docs/platform/architecture-map.md:1217 docs/platform/architecture-map.md#phụ-lục-b-sổ-đăng-ký-hệ-idtên-gọi-str47-record-adr0017 -> docs/platform/architecture-map.md
docs/platform/architecture-map.md:1232 docs/platform/architecture-map.md#architecture-map -> docs/platform/architecture-map.md
docs/platform/component-boundary.md:13 docs/platform/component-boundary.md#fgos-component-boundary-advisory -> docs/platform/component-boundary.md
docs/platform/holder-lock/spec.md:51 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/host-invocation-routing/README.md:100 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/host-invocation-routing/verification/source-preservation-audit.md:31 ../../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/packaging-distribution/spec.md:423 docs/platform/component-boundary.md#component-boundary -> docs/platform/component-boundary.md
docs/platform/packaging-distribution/spec.md:426 docs/platform/component-boundary.md#component-boundary -> docs/platform/component-boundary.md
docs/platform/process/spec.md:50 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/run-supervisor/spec.md:58 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
docs/platform/runner/README.md:68 ../component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md
docs/platform/ui-spec/README.md:55 ../component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md

19 anchored links, 0 unresolved
```

Links without an anchor (`component-boundary.md`, `architecture-map.md` as a whole file) keep resolving: both files stay. Moved targets: `#fgos-component-boundary-advisory`, `#bản-đồ-kiến-trúc-...`, `#d-adr0010-...`, `#9-luật-vận-hành-bản-đồ`, `#phụ-lục-b-...`, which sat in the carriage.

## After the move (anchors checked with `node scripts/list-doc-anchors.mjs --check`, the repo anchor authority)

```
OK   docs/knowledge/decisions-index/decision-record.md:15 docs/platform/system-architecture/history/architecture-map-carriage.md#d-adr0010-bản-đồ-kiến-trúc-là-bản-chuẩn -> docs/platform/system-architecture/history/architecture-map-carriage.md
OK   docs/platform/README.md:118 component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/README.md:152 system-architecture/history/architecture-map-carriage.md#9-luật-vận-hành-bản-đồ -> docs/platform/system-architecture/history/architecture-map-carriage.md
OK   docs/platform/README.md:153 component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md
OK   docs/platform/holder-lock/spec.md:51 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/host-invocation-routing/README.md:100 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/host-invocation-routing/verification/source-preservation-audit.md:31 ../../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/packaging-distribution/spec.md:423 docs/platform/component-boundary.md#component-boundary -> docs/platform/component-boundary.md
OK   docs/platform/packaging-distribution/spec.md:426 docs/platform/component-boundary.md#component-boundary -> docs/platform/component-boundary.md
OK   docs/platform/process/spec.md:50 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/run-supervisor/spec.md:58 ../component-boundary.md#4-current-high-level-components -> docs/platform/component-boundary.md
OK   docs/platform/runner/README.md:68 ../component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md
OK   docs/platform/ui-spec/README.md:55 ../component-boundary.md#5-how-to-change -> docs/platform/component-boundary.md

13 anchored links, 0 unresolved
```

Repointed: decision-record.md:15 and docs/platform/README.md:152 (to the snapshot), component-boundary.md Related/§2/§6 and architecture-map.md Related (to the snapshots). Links inside the moved text: `architecture-map.md#phụ-lục-b-...` now points at the snapshot; `architecture-map.md#architecture-map` (x3) still resolves to the H1.
