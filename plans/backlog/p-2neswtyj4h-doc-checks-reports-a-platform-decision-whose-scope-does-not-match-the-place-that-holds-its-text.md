---
id: p-2neswtyj4h
title: doc-checks reports a platform decision whose scope does not match the place that holds its text
status: proposed
area: documentation
workType: task
created: 2026-12-27
createdBy: shaper:fgos-flk6@fg-server
---

# Why

A reader finds a decision in two steps: its scope in docs/decisions/index.md, then the holder of that scope in the table of docs/platform/governance.md. Nothing checks that the holder really carries the decision. On main 462697a872 the scope of D-ADR0055 (event truth is sealed changesets as git objects), D-ADR0057 (Git is one foundation component) and D-ADR0058 (Git publication recovery after a crashed seal) is platform-foundations, while their text is in docs/platform/store/spec.md and docs/platform/git/spec.md, and fgos decision-index --check, fgos coding authority check --all and render --check do not report it: the mismatch was found by reading. The documentation spec gives the checking of maintained documentation to its subcomponent doc-checks.

# Done when

The existing documentation check reports each decision of docs/decisions/index.md whose heading is not found in the holder its scope resolves to, naming the decision, its scope and where the text was found, if anywhere. A decision placed correctly is not reported, and the current index has no unexplained report.

# Notes

Asked for by the owner on 2026-12-27 while shaping ds-kfkfpfxwt3 (p-iumxmviudu), which corrects the known wrong scopes and adds no check; do this after it. Extend the check that exists, no new verb. To settle first: some holders are a directory or an area whose narratives live in another file of the same area, so the lookup must accept those. doc-checks has no row of its own in the component authority model, and the decision index belongs by design to the planned Reading surfaces subcomponent.
