# Area mapping of open backlog rows

Every open (`proposed`) backlog row now names its component in `area`: a component id of `packages/component-authority/model/components.yaml`, or `unplaced`. `done` and `dropped` rows are untouched.

## How a row was placed

- `scan`: the component tag the tier scans gave the row (`plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-0.md` .. `scan-tier-9.md`), resolved to the model id or its alias.
- `judgment`: a row the scans did not tag, or whose scan tag named a retired or lowest-tier-by-rule component; placed by the code its Done-when changes.
- `unplaced`: nothing in the model owns the code the row changes, or the row does not say what code it changes. Reason per row below.

Placed by scan tag: 217. Placed by judgment: 88. Unplaced: 66. Total open rows: 371.

## Old area, new area, count

| old area | new area | count |
|---|---|---|
| git | git | 23 |
| packaging-distribution | packaging-distribution | 18 |
| platform-foundations | unplaced | 15 |
| supervision | supervision | 14 |
| observe | observe | 13 |
| component-authority | component-authority | 12 |
| platform-foundations | process | 10 |
| runner | runner | 10 |
| supervisor | supervision | 9 |
| general | unplaced | 8 |
| session-host | session-host | 8 |
| tests | unplaced | 8 |
| execution | execution-core | 6 |
| execution | seat-binding | 1 |
| platform-foundations | git | 7 |
| mailbox | agent-mailbox | 6 |
| collaboration-degree-part-b | workflow | 5 |
| event-store | event-store | 5 |
| process | process | 5 |
| run-supervisor | run-supervisor | 5 |
| workflow | workflow | 5 |
| agent-confinement | agent-confinement | 4 |
| core | unplaced | 4 |
| general | work-state | 4 |
| holder-lock | holder-lock | 4 |
| platform-foundations | host-surface | 4 |
| platform-foundations | packaging-distribution | 4 |
| runner | execution-core | 4 |
| supervision | session-host | 4 |
| distribution | packaging-distribution | 3 |
| general | execution-core | 3 |
| general | host-surface | 3 |
| identity | identity | 3 |
| runner | executor-model | 3 |
| seat-binding | seat-binding | 3 |
| str46-io-contract | unplaced | 3 |
| supervision | unplaced | 3 |
| test | unplaced | 3 |
| workflow-case-ledger-and-admission | workflow | 3 |
| agent-mailbox | agent-mailbox | 2 |
| config | config | 3 |
| gateway | fgos-gateway | 2 |
| general | enduser-docs-index | 2 |
| general | packaging-distribution | 2 |
| git | supervision | 2 |
| observe | coding-domain | 2 |
| plan-contract | unplaced | 2 |
| runner | agent-confinement | 2 |
| runner | agent-protocol | 2 |
| runner | run-supervisor | 2 |
| supervisor | unplaced | 2 |
| testing | unplaced | 2 |
| tooling | unplaced | 2 |
| work | work-state | 2 |
| agent-context-engine | agent-context-engine | 1 |
| agent-mailbox | packaging-distribution | 1 |
| agent-start-context | agent-start-context | 1 |
| agent-tooling | unplaced | 1 |
| backlog | supervision | 1 |
| cli | host-surface | 1 |
| collaboration-degree-part-b | coding-domain | 1 |
| collaboration-degree-part-b | execution-core | 1 |
| component-authority | platform-foundations | 1 |
| component-authority | runner | 1 |
| context-engine | agent-context-engine | 1 |
| context-engine | agent-start-context | 1 |
| convention | convention | 1 |
| core | domain-registry-loader | 1 |
| dispatch-worker-hygiene-and-recovery | execution-core | 1 |
| dispatch-worker-hygiene-and-recovery | packaging-distribution | 1 |
| dispatch-worker-hygiene-and-recovery | unplaced | 1 |
| dispatch | execution-core | 1 |
| dispatch | seat-binding | 1 |
| docs | unplaced | 1 |
| documentation | write-door | 1 |
| domainization | domain-registry-loader | 1 |
| domainization | packaging-distribution | 1 |
| execution | executor-model | 1 |
| execution | unplaced | 1 |
| general | domain-components | 1 |
| general | executor-model | 1 |
| general | git | 1 |
| general | supervision | 1 |
| general | terminal-control | 1 |
| git | unplaced | 1 |
| git | write-scope | 1 |
| governance | unplaced | 1 |
| harden | unplaced | 1 |
| host-runtime | host-runtime | 1 |
| host | host-surface | 1 |
| land | supervision | 1 |
| main-checkout | unplaced | 1 |
| mvp2-scope-test-infra | host-surface | 1 |
| owner-questions | questions | 1 |
| packaging-distribution | config | 1 |
| packaging-distribution | platform-foundations | 1 |
| packaging | dispatch-transport | 1 |
| packaging | packaging-distribution | 1 |
| planning | unplaced | 1 |
| plans | supervision | 1 |
| platform-foundations-half-done-on-branch-rust-verb-migration-program-s23-p01-gitdriver-topology-at-now-reads-the-disk-without-building-a-driver-so-a-root-read-no-longer-runs-the-floor-probe-or-creates-the-state-root-for-the-topology-step-opc-reviewed-2026-11-15-the-lazy-driver-for-the-rest-of-the-door-is-still-open | git | 1 |
| platform-foundations | config | 1 |
| platform-foundations | durable-file | 1 |
| platform-foundations | event-store | 1 |
| platform-foundations | herdr-transport | 1 |
| platform-foundations | holder-lock | 1 |
| platform-foundations | identity | 1 |
| platform-foundations | platform-foundations | 1 |
| platform-foundations | runner | 1 |
| platform | supervision | 1 |
| release | run-supervisor | 1 |
| release | unplaced | 1 |
| runner-dispatch | execution-core | 1 |
| runner | config | 1 |
| runner | run-result | 1 |
| runner | unplaced | 1 |
| security | config | 1 |
| security | fgos-gateway | 1 |
| security | unplaced | 1 |
| session rotation | session-rotation | 1 |
| session-host | agent-mailbox | 1 |
| session-host | execution-core | 1 |
| session-host | session-rotation | 1 |
| str92 | unplaced | 1 |
| supervision | questions | 1 |
| supervisor | session-host | 1 |
| terminal-control | terminal-control | 1 |
| test-helpers | unplaced | 1 |
| testing | agent-protocol | 1 |
| testing | execution-core | 1 |
| test | packaging-distribution | 1 |
| tests | git | 1 |
| tests | packaging-distribution | 1 |
| tests | workflow | 1 |
| windows | config | 1 |
| work-state | host-surface | 1 |
| workflow-case-ledger-and-admission | runner | 1 |
| worktree | git | 1 |
| work | workflow | 1 |

## Open rows per stack tier

| stack tier | open rows |
|---|---|
| T0-native | 20 |
| T1-identity | 30 |
| T2-workspace | 37 |
| T3-event | 43 |
| T4-agent-runtime | 17 |
| T5-execution | 38 |
| T6-workflow | 15 |
| T7-domain | 8 |
| T8-delivery | 49 |
| T9-surface | 48 |
| unplaced | 66 |

## Unplaced rows and why

| row | reason |
|---|---|
| STR27 | a fleet orchestrator service that no component owns yet |
| STR38 | a human-UI listener whose host component is not declared |
| STR48 | an attention/push channel that no component owns yet |
| STR62 | its Done-when is undetermined until production evidence arrives |
| STR70b | no valid home exists for the raw backstop (the row says so) |
| STR71 | gate question wording quality; no component owns the writing of a question |
| p-265qfonr5w | the shared helper's home is undecided across six call sites in several components |
| p-2qle2tjflb | a discussion to be written; it changes no component code |
| p-2ti4sg4kph | test and build:skills harness; the test infrastructure has no owning component |
| p-36af7086 | a comparison experiment on an outside project; it changes no component code |
| p-4vjneux6wv | the distill skill lives under core/skills/distill/, which no component's paths cover |
| p-56oslt7ejt | lead skill text under core/skills, which no component owns |
| p-58f890f3 | a skill document under core/skills, which no component owns |
| p-6ewcirmom5 | a CI job; CI has no owning component |
| p-782e25aa | one-off migration of a test-drive project store; no component owns it |
| p-7pld4d5ka5 | a ledger note to another lane; it changes no code |
| p-99592f2a | anti-loop.mjs of the str46 migration; no live component owns that file |
| p-a4763bywbo | documentation edits from a ledger hand-off; the owning surface is undecided |
| p-b822cf9f | one-off migration of a live store with a script; no component owns it |
| p-bazzipipk5 | scripts/project-agents.mjs, which no component owns |
| p-bck5j3zmu5 | scripts/plan-contract-check.mjs, which no component owns |
| p-cf1280a6 | the cause is not yet known, so the code to change is not known |
| p-dc785743 | the bee write-guard of another tool; no component owns it |
| p-ftn2uvbz6i | a harness hook outside any component's paths |
| p-gd4clo7tkn | operational cleanups on other machines; no code changes |
| p-gjurdvd6a7 | a measurement after a release; no code changes |
| p-gzi4phphm5 | the Done-when does not say which crate's test is changed |
| p-hbpacxb3mw | an unverified list of points; no single component is named |
| p-hzs2roh4y3 | scripts/plan-contract-check.mjs, which no component owns |
| p-ibsx7yqgzw | RUL ids across many specs; no single component owns them |
| p-ivmvh7y2hf | planning skill text under core/skills, which no component owns |
| p-j6xjp7vyzm | a discussion to be shaped; it changes no component code |
| p-jfa2jsuhil | a rule file under .claude/rules, which no component owns |
| p-jsmlktofj4 | the cause of the failing architecture test is unproven, so the code to change is unknown |
| p-kit7zjkw55 | scripts/project-agents.mjs, which no component owns |
| p-lkzx3oygy4 | scripts/plan-contract-check.mjs, which no component owns |
| p-lw2ozhscp5 | scripts/run-tests.mjs staging; the test harness has no owning component |
| p-mepuhdcxuy | the home of a shared test-support module is undecided between two crates |
| p-msgissf743 | test temp-dir cleanup across many suites; test infrastructure has no owning component |
| p-ob4tkazsbg | wording of the design principles; no component owns the principles text |
| p-oirxsdlu3y | skill text under core/skills, which no component owns |
| p-oisgk74z6a | a measurement after release; no code changes |
| p-olifa4mlty | test temp-dir cleanup across many suites; test infrastructure has no owning component |
| p-pbebee63t6 | the test witness of the suite; test infrastructure has no owning component |
| p-pif5xjrocn | test config fixture helpers; test infrastructure has no owning component |
| p-pijh7txeft | scripts/plan-contract-check.mjs, which no component owns |
| p-po4nkcyzfq | spans every twin module across components and the Node-to-Rust inventory |
| p-q7rjys3wgu | scripts/run-tests.mjs temp directory; the test harness has no owning component |
| p-qetjbjkmwr | run-tests script and machine memory limits; no component owns them |
| p-qkrdwo5xj6 | a nightly CI workflow; CI has no owning component |
| p-qvgaqip4tj | scripts/plan-contract-check.mjs, which no component owns |
| p-r4u2ewexvn | a role spanning several components; no single owner is named |
| p-slv7twfhtz | scripts/project-agents.mjs, which no component owns |
| p-srf5nqbodo | a process discussion about stabilizing; it changes no component code |
| p-t2dhvgxby5 | the check it fixes belongs to a retired component and no live component owns it |
| p-uagjwlfowo | the granting door for a full-suite run is undecided |
| p-ufct7fpugf | a discussion to be shaped; it changes no component code |
| p-vhbgs3rtva | a shared parser rule spanning config and mailbox; the owner is undecided |
| p-vhjsoaicy5 | the Node scripts that read /proc are not named, so the code to change is unknown |
| p-wrohrsasnp | a discussion on verification and evals; it changes no component code |
| p-xd3yfovkgm | the cause (seat prompt or tool-name mapping) is unproven, so the code to change is unknown |
| p-xmhizybucq | scripts/run-tests.mjs; the test harness has no owning component |
| p-y4jpw2klyi | test lock-holder helper cleanup; test infrastructure has no owning component |
| p-yd5xulzrqm | checked-in settings of the main checkout; no component owns them |
| p-z5cxep5x6h | a test proof of the session type screen; the crate under test is not named |
| p-ze62ygxmgw | branch housekeeping; it changes no component code |
