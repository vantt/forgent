# Phase 4 report

- components.yaml: removed the admission-peer.mjs exception (default infra); workflow paths now include docs/platform/workflow/.
- layers.yaml: T6-workflow meaning names the workflow component.
- component-boundary.md: both operation-choice lines point to src/runner/operation-choice.mjs.
- workflow/spec.md: RUL-WF-13 records testedDigest -> receipt -> stale read; 7.8 records domain/guide-derived slice table and activity roles with refusals slice-table-missing, guide-activity-missing, guide-activity-ambiguous.
- Verify: architecture + doc-health tests 114 pass, 0 fail; rg operation-choice shows live path. Edits made directly (no fgos authority declare needed).

Status: DONE
