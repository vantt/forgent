---
id: p-ugay7ocubn
title: the pre-commit documentation hook refuses a commit for a check whose onFail is record
status: done
statusC: done
area: documentation
workType: task
created: 2026-12-30
createdBy: agent:claude-33tl@fg-server
---

# Why

In .githooks/pre-commit (the function that reads fgos doc check --staged --json), the loop over data.commit.groups adds the findings of every check with passed false to the refusal, without reading the check's onFail. search-again and near-copy default to onFail record (docs/platform/documentation/subcomponents/doc-writer-door/spec.md section 6.6: recorded, never refused), and the answer's commit.passed is true, yet the hook refuses. Seen on 2026-12-30 in phase 6 of plan 261127-1003-h2-step2-core-write-door: an evidence line grown into docs/how-to/use-fast-test-feedback-commands.md was refused with a search-again finding while fgos doc check --staged printed 'recorded, not refused', and the runner's commit of that retrospective worker failed with commit-failed:git-error. The spec says up to 30 percent of real edits get this finding, so many honest doc commits would be refused.

# Done when

A staged change whose only failed check has onFail record commits, and the finding is still printed as a warning; a check with onFail refuse still refuses; one test in test/e2e/root-file-guard-hook.test.mjs owns this rule.

# Notes

Found by the lead of the plan while committing a retrospective slip. The hook was landed by phase 14 (aeeb30a044). Fix: take a check's findings into the refusal only when its onFail is refuse.
