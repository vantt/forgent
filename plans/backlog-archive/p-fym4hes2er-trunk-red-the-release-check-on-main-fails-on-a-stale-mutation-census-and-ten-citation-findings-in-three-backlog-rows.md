---
id: p-fym4hes2er
title: "Trunk red: the release check on main fails on a stale mutation census and ten citation findings in three backlog rows"
status: wontfix
statusC: dropped
area: distribution
workType: task
mergedInto: p-fbk5t3w4it
created: 2026-12-22
createdBy: supervisor:fgos-gfuj@fg-server
---

# Why

Release ticket c-1716149-1797921247906 on fg-server ended checks-failed on 2026-12-22 after 26 minutes, so no release goes out from main. Two failures repeat every time and do not depend on load. First, test/setup/git-mutation-census.test.mjs says the census was not built from this payload: commit 7515ddf621 changed core/skills/fgos-coach/SKILL.md and core/skills/fgos-supervisor/SKILL.md without regenerating it. Second, scripts/check-decision-citation-drift.mjs reports ten findings: rows p-j25efa44vd, p-kseqejvrjg and p-visehu5hoy cite decision ids that are local to a discussion.

# Done when

On main, test/setup/git-mutation-census.test.mjs and test/scripts/check-decision-citation-drift.test.mjs both pass, and the next fgos release run shows neither among its failures.

# Notes

Fix for the rows: write the content of the cited decision in place of its id. The other failures of the ticket are timeouts in test/distribution/native-addon.test.mjs and test/rust-host/dev-host.test.mjs, owned by p-fqka5xu435; they also failed when rerun alone, while other agents were running on the machine. Why the census goes stale on a land is p-mvzxcjqlj2. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1716149-1797921247906.log.
