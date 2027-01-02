---
id: p-226whpcqyy
title: "Recheck of fgos doctor on the newest activated release: four fail rows remain that no row owns as one set"
status: proposed
area: packaging-distribution
workType: task
created: 2027-01-02
createdBy: agent:claude-33tl@fg-server
---

# Why

Measured on 2027-01-02 on the activated release (fgos doctor --json, read-only): 4 checks report fail. provider-capacity-state (gemini-tetcu72 quota-limit quarantine, xai-vantt auth-token manual-clear), confined-pane-accounts (executor glm, no runner.llmAccounts pool for z-ai in the global config), active-release-matches-checkout (changed=3 files between the activated payload and the working tree), credential-copies-retained (private home of attempt head-sandbox-proof). The same four were named in the earlier chat on an older release; the chat also saw run-attempts-stuck (10 runs without a holder, one cannot close because its release was deleted), which this recheck did not list as fail.

# Done when

Each of the four fail rows is cleared or has its own owning row, and fgos doctor reports no fail on the activated release.

# Notes

The chat guessed the gemini quarantine is why gemini workers failed with infra-exec-failed; never confirmed. Related open rows: p-uykdzhkrp5 (install refuses on an expired quota quarantine), p-drz2pckiuy (install refuses on doctor checks about machine state). active-release-matches-checkout is expected to move whenever main is ahead of the activation.
