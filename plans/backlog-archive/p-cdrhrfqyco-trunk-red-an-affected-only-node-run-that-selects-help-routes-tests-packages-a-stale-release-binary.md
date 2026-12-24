---
id: p-cdrhrfqyco
title: "Trunk red: an affected-only node run that selects help-routes tests packages a stale release binary"
status: done
statusC: done
area: packaging-distribution
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zlrs@fg-server
---

# Why

On 2026-12-23 the closing gate of plan 261223-1159 (ticket c-23339-1798005960278, fg-server) reported 3 cases of test/rust-host/help-routes.test.mjs as introduced by the plan. The lead found that the release binary in the shared cargo target was older than commit 4af4d92e1a and lacked its workType help text, and that the same branch with a fresh release build passes all 8 help cases. A chosen run in scripts/run-tests.mjs builds the release artifacts only when a selected file reads releaseOutputDir; help-routes.test.mjs stages through buildRustDistribution and never names releaseOutputDir, so no build happens and the gate blames a plan that did nothing.

# Done when

A chosen node run that selects test/rust-host/help-routes.test.mjs, alone or with others, builds the release artifacts from the checkout under test before the file runs, and so does any other file that stages through buildRustDistribution. The proof that owns the chosen-run build decision covers this case. No assertion of help-routes is dropped.

# Notes

Owner of this trunk red: head:supervisor-forgent, until a plan takes it. Reported by head:lead-forgent-261223-1159-fast-p-bb6d6 (event 1b20fe2dfa40820f). Source: scripts/run-tests.mjs around line 1277 (readsReleaseOutputDir). The supervisor read the source; it did not rerun the test. Not the 60 s overrun of p-clt7rgpmur.
