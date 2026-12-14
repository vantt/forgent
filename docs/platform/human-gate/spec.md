# Human Gate Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority that decides whether a guarded step needs a human, asks, turns a human answer into a grant and refuses a guarded step without one
Design status: Owner decisions 55 and 56 (plans/261021-1118-harden-low-layers-bottom-up/plan.md); planned in plans/261030-1029-harden-gate-door-two-levels
Implementation: Partial: `packages/human-gate/rust` (crate fgos-human-gate, pure domain) holds the level names, decide, ask, grant, require, show and risk; the host adapter `apps/fgos/src/wiring/gate_level.rs` reads the level (operation `gate.level.show`, verb `fgos gate-bypass`); the guarded callers move onto the door in the plan's later phases
Canonical: Yes for the scope below
Owner: Human gate component
Source: packages/human-gate/rust (crate fgos-human-gate)
Contracts: packages/host-runtime/rust/src/catalog.rs (`gate.level.show`)
Provenance: plans/261030-1029-harden-gate-door-two-levels/plan.md (revision of 2026-12-14)
Writer type: Agent draft writer
Canonical for: The gate-bypass level, the gate decision, the gate grant and enforcement at guarded steps
Use this when: Changing when a step needs a human, how a human approves it, or what a step without approval does
Do not use this for: The question record and its answer (questions), Work item status (work-item)
Last reviewed: 2026-12-14
Related:
- docs/platform/questions/spec.md
- docs/platform/config/spec.md
- plans/261030-1029-harden-gate-door-two-levels/plan.md
```

## 1. Purpose and owned decisions

Some steps must not run without a human: accepting the context of an item, accepting its plan, merging its work, a
Workflow step marked for consent. The decision whether such a step needs a human, and the proof that a human agreed,
must live in one place that an agent cannot write for itself.

This component owns:

| Decision | Owner here |
|---|---|
| The gate-bypass level names (`off`, `light`, `standard`, `heavy`) and what each lets pass | the decision; the host reads a project's level (section 3) |
| Whether a guarded step runs without a human (`auto`) or asks (`ask`) | the decision |
| What counts as a grant | the grant: a policy grant, or an approving answer through a human channel |
| Refusing a guarded step that holds no grant | `require`, called by the guarded verb |

It does not own: the question record, its answer and who may answer (questions); the status of a Work item, including
`awaiting-human` (work-item); the risk paths table (config section `riskPaths`, read here).

## 2. Shared entities

| Entity | Meaning |
|---|---|
| Subject | What a gate is about: its kind (`context`, `plan`, `merge`, `workflow-step`), its ref (`work:<id>` or `case:<run>#<step>`), the facts of the action and an optional digest |
| Frame | The bounds a grant covers: the declared writes and their risk class; a change inside the frame does not ask again |
| Ask | One owner question asked through the questions door for a subject, with the option that approves |
| Grant | A policy grant (the level allowed it) or an approving answer to the door's question given through a human channel |
| Level | The project's `gateBypass.level`; each higher level lets larger work pass without asking |

## 3. Level and ports

- The level is read from the effective config of the project the caller acts on (project file, then the machine's
  global file, then the bundled standard). It fails closed: a refused config, an unknown value or no `HOME` reads as
  `off`. A directory with no project answers the default and creates nothing.
- The standalone `.fgos/gate-bypass.json` of the old shape is not read (owner answer Q1 (a), decision 56). Set the
  level with `fgos config set gateBypass.level <value>`.
- Read operation `gate.level.show` (provider `gate.level.show.builtin`, contracts `gate.level.show.request` and
  `gate.level.show.outcome` 1.0.0), served natively by `fgos gate-bypass`; envelope `data.level`.
- The crate reads no file: the level is an input of the decision. The host's adapter
  (`apps/fgos/src/wiring/gate_level.rs`) reads it through the effective config (`fgos-config`) and the project root
  resolver (`fgos-git` `invocation_root`), and serves `gate.level.show`. The component has no infrastructure
  exception.
