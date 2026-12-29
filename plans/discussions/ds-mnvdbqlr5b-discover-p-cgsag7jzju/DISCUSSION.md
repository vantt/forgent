---
id: ds-mnvdbqlr5b
title: "Discovery: Give the test tooling scripts a component owner"
status: settled
source:
  - p-cgsag7jzju
created: 2026-12-25
case: wf-run-1798157656378-74fcf872
---

# Discovery: Give the test tooling scripts a component owner

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Give scripts/run-tests.mjs and scripts/lib/test-{dep-recorder,file-cpu,file-watchdog,git-config-guard,shards}.mjs a component the authority check covers. The retirement branch of Done-when does not apply to them: plan 261215-1327 is done, deleted test-affected.mjs and kept run-tests.mjs as the project's runner. Recommended approach, for planning to confirm and not an owner decision: add a test-tooling row, add scripts/ to coverage.roots and list every other scripts/ file or directory in coverage.ignore, so paths do not change and no rule changes.

## 4. Quyết định đã chốt

**D1**

> Technical constraint: the files to own are run-tests.mjs and the five scripts/lib/test-*.mjs files; test-affected.mjs and test-deps.mjs no longer exist.

**D2**

> Technical constraint: a coverage root is a directory prefix, so a single script cannot be a root; coverage.ignore accepts single files and directories.

**D3**

> Recommendation (not locked): do not satisfy the item by making a component live through uncovered paths, because the check would still not cover the files; do not widen the item to placing every script.

## Hand-off

**Outcome (the item as written)**

> Give the test tooling scripts a component owner
> 
> 
> # Why
> 
> Plan 261215-1236 criterion AC8 wanted a test-tooling component, but scripts/ is not a coverage root: a live component there fails status-without-code, and covering scripts/ adds 74 unowned files. The owner chose on 2026-12-17 to keep this as named debt.
> 
> # Done when
> 
> scripts/run-tests.mjs, scripts/test-affected.mjs and scripts/lib/test-*.mjs belong to a component that the authority check covers, or they are retired with the Node test runner.
> 
> # Notes
> 
> Source: plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md, named debt. Revisit after plan 261215-1327 settles the test runner.

**Verify command**

> grep -qE '^- id: test-tooling$' packages/component-authority/model/components.yaml && grep -qE '^[[:space:]]+- scripts/$' packages/component-authority/model/layers.yaml && fgos coding authority check --diff "$(git merge-base HEAD main)"

**Evidence**

> plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md:82 - test-tooling was not added because scripts/ is not a coverage root; the two options named were covering scripts/ or allowing uncovered live components
> plans/261215-1327-coding-pack-test-and-verify/plan.md:4 - status: done
> plans/261215-1327-coding-pack-test-and-verify/plan.md:57 - scripts/run-tests.mjs stays as the fgOS project's own runner
> plans/261215-1327-coding-pack-test-and-verify/plan.md:59 - scripts/test-affected.mjs and scripts/lib/test-deps.mjs are deleted
> packages/component-authority/model/layers.yaml:132 - coverage.roots are src/, packages/, apps/, domains/; scripts/ is absent
> domains/coding/rust/src/authority/check/edges.rs:125 - covered_files treats every root as a directory prefix and an ignore entry as a directory or an exact file
> domains/coding/rust/src/authority/check/rules.rs:432 - a live component needs a covered file, a provided contract or an owned door
> docs/platform/component-authority/spec.md:186 - the spec lists the fgOS coverage roots and must change with the model
> packages/component-authority/model/doors/process-facts-proc.yaml:40 - scripts/run-tests.mjs is already named in a door file
> package.json:52 - npm test runs scripts/run-tests.mjs

Source: p-cgsag7jzju

discussion: settled
