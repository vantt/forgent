# Phase 4 live facts still only in the moved carriage (named debt, criterion 9, [debt-ok])

Method: read the headings of both snapshots and grepped each distinctive term across `docs/platform/**` outside
`history/`. It is a targeted scan, not a line-by-line audit. No owning spec was edited.

| Carried passage | Live fact | Owning component and spec | Held there? |
|---|---|---|---|
| architecture-map-carriage.md "Event ≠ Signal — bảng luật" (§4 Physics) | event = durable past fact, pulled; signal = lossy push pointer; a reactor must re-read before acting; anti-loop precedes signal | `event-store`, `docs/platform/event-store/spec.md` | No: the spec has no event/signal distinction (grep "Event ≠ Signal" found none outside history) |
| architecture-map-carriage.md "9 · Luật vận hành bản đồ" rule 2 (five reserved words `event` `state` `store` `signal` `run`) | naming rule for modules and concepts | `component-authority`, `docs/platform/component-authority/spec.md` | No: grep "reserved word" / "từ dành riêng" found none outside history |
| architecture-map-carriage.md "9 · Luật vận hành bản đồ" rule 1 (a new module or slice needs its registry row before code) | process rule | `component-authority` | Partly: the spec's declare rules require approval and a row, not the "row before code" wording |
| architecture-map-carriage.md "Vòng phản ứng" (reaction loop, future fan-out engine) | planned design, not live | none | Not a live fact; stays provenance |
| component-boundary-advisory-carriage.md §18 "Implementation Reality" and §19 "Rust Replacement Candidates" | file paths cited there are largely deleted (the text itself carries "deleted in ..." markers) | various | Stale; no live fact to carry |

Everything else in both carriages is advisory ("Canonical for: nothing") or retired decision narrative whose owner is
`docs/platform/platform-foundations.md` "Lịch sử quyết định". Candidates for the closing report: rows 1-3.
