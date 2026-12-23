---
id: p-jqecyf6na2
title: Confined seats can still read ~/.ssh and ~/.config/gh
status: proposed
area: agent-confinement
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-vm7v@fg-server2
---

# Why

Loaded text tells confined heads and workers to use gh (the AgentKit rule and several ak-* skills), and one skill reference uses gcloud compute ssh, so both credential directories stay visible in the cage. No actual run was measured.

# Done when

Either both directories are hidden from confined seats and no text loaded for them tells them to use gh or ssh, or the owner has accepted that a named one stays visible, recorded in the agent-confinement spec.

# Notes

Debt on criterion 6 (debt-ok). Uses are listed in plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/research-261223-0904-git-credential-use.md. Closing report: plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/lead-261223-2054-heads-ask-less-closing.md.
