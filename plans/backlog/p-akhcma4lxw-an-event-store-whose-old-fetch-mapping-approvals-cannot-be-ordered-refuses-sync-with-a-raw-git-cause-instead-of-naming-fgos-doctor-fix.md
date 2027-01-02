---
id: p-akhcma4lxw
title: An event store whose old fetch-mapping approvals cannot be ordered refuses sync with a raw Git cause instead of naming fgos doctor --fix
status: proposed
area: event-store
workType: bug
source:
  - discussion:ds-vtd7ibasfm
created: 2026-12-25
createdBy: planner:fgos-gr6t@fg-server2
---

# Why

When the approvals in the Git journal predate the config sequence, `refspec::pinned_url` (packages/event-store/rust/src/refspec.rs) passes Git's `fetch-provenance-order-unknown` through as `event-store-io`. The reader is not told what to do, although `fgos doctor --fix` records one ordered approval again when every old one names the present URL (`mapping_record`, apps/fgos/src/wiring/doctor/git.rs). When they name different URLs, doctor reports `event-store-remote-changed`, while `fgos events status` shows no recorded URL (packages/event-store/rust/src/diagnostics.rs), so a person cannot see which address was approved.

# Done when

The refusal for approvals that cannot be ordered names the way out in the store's own words, and a person can see the approved URLs when they differ from the present one; a test covers each case.

# Notes

Found while planning p-32aibvgmma, whose approved criteria cover only the missing record, the missing mapping and the changed URL. Found by reading the code, not met in a live clone.
