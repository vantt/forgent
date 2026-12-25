---
id: ds-pfa64gqshu
title: "Discovery: startContext.languages description says to set it for a project with Node tests and no package.json"
status: settled
source:
  - p-3y4wu5fmbw
created: 2026-12-25
case: wf-run-1798163442105-e648f961
---

# Discovery: startContext.languages description says to set it for a project with Node tests and no package.json

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Node is detected only by package.json, and a set startContext.languages wins over detection and picks the Node adapter. The description does not name the case of Node tests with no package.json, so one sentence there closes the row.

## 4. Quyết định đã chốt

**D1**

> The sentence says to set languages to include node for a project with Node tests and no package.json. Because a set value replaces detection, it should be clear that the value lists every language of the project (for example rust and node).

**D2**

> A search of docs, core and packages found the description text only in the schema, and core/config-standard/startContext.yaml has no languages line, so no committed rendered file is expected to change.

**D3**

> Add one changelog.d fragment, because the description is text a user of fgOS sees.

**D4**

> An earlier fast-lane attempt on 2026-12-20 was withdrawn because the schema file is a guarded path, so this change needs a path other than the fast lane unless that rule has changed since; this was not re-checked.

## Hand-off

**Outcome (the item as written)**

> startContext.languages description says to set it for a project with Node tests and no package.json
> 
> 
> # Why
> 
> A project with Node tests but no package.json is not detected as Node, so the Node toolchain adapter is not chosen. The override startContext.languages already exists and is tested, but its description does not tell a user this is the case to set it for (found closing p-z3qsttp7zf).
> 
> # Done when
> 
> The description of languages in core/config-schema/startContext.schema.yaml carries one sentence naming that case, the rendered config docs are regenerated, and the config checks pass.
> 
> # Notes
> 
> One-hunk row, used as the live proof of plan 261219-2354-fast-lane-hardening criterion 7 (p-blfp65bwfp).

**Verify command**

> cargo test -p fgos-config

**Evidence**

> core/config-schema/startContext.schema.yaml:13 - the languages description names detection and 'a set value wins' but not the Node-tests-without-package.json case
> packages/config/contracts/detected.v1.json:4 - languageMarkers detects node only by package.json
> domains/coding/rust/src/test/toolchain.rs:83 - the Node toolchain adapter is added when the languages include node
> domains/coding/rust/src/test/toolchain.rs:90 - project_languages reads the effective value of startContext.languages
> core/config-standard/startContext.yaml:4 - the standard file carries entryPersona only, with no rendered languages line
> docs/platform/config/spec.md:239 - @fgos:doc lines are rendered from the schema description and rewritten only by doctor --fix or config refresh-docs, after an $id revision or standard value change
> plans/261219-2354-fast-lane-hardening/reports/live-proof-261220.md:10 -the fast lane refused this row's only file as a guarded path

Source: p-3y4wu5fmbw

discussion: settled
