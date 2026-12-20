# Project Direction Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define who owns a project's vision, mission and ordered strategic themes, and where each lives
Design status: Accepted
Canonical: Yes
Owner: Project Direction component
Source: plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md
Contracts: docs/platform/project-direction/contracts/strategic-themes.v1.json
Last reviewed: 2026-12-20
Related:
- docs/platform/component-boundary.md
- docs/platform/work-state/spec.md
- docs/platform/vision.md
Implementation: Data and docs only; the theme file is read by the work-item door at set time
Provenance: Written for plan 261220-1727-goal-chain-themes-and-goals phase 01
Writer type: Agent, from owner-settled decisions
Canonical for: What the vision, the mission and a strategic theme are, their order, and the file that holds the themes
Use this when: Reading or changing a project's strategic themes, or asking where vision and mission live
Do not use this for: Goals, their facts, ranking or the backlog door (work-item), or pull order (supervision)
Supersedes: None
Superseded by: None recorded
```

## 1. Purpose

The chain that explains why work is chosen is: vision, then mission, then strategic theme, then goal, then work item
This component owns the first three levels and their order. It defines a common shape for every project that
uses fgOS; each project keeps its own content.

## 2. The levels it owns

| Level | Meaning | Where it lives |
|---|---|---|
| Vision | What the product is and where it points: the positioning line of the product. | `README.md` and `docs/platform/vision.md` for fgOS. The word "vision" names only this level. |
| Mission | Why fgOS exists and what it is not for. | D-ADR0035 (fgOS serves other projects and business workflows, not itself) in `docs/platform/platform-foundations.md` and `core/instructions/mission-boundary.md`; this spec copies nothing. |
| Strategic theme | A long-lived direction that ranks goals, such as "stable" or "fast". | One prose file per project, resolved by `fgos convention path --kind strategic-themes`; for fgOS `plans/strategic-themes.md`. |

A goal, the level below, belongs wholly to `work-item`: its meaning, facts, door, writer and closing are in
`docs/platform/work-state/spec.md`. This spec defines no goal semantics.

## 3. The strategic theme file

- **Shape.** One markdown file. Its head is YAML frontmatter with a list `strategicThemes`, each entry
  `{id, rank, status, review, title}`, checked against `contracts/strategic-themes.v1.json`. Ids are unique; ranks are a
  dense order from 1; `status` is `active`, `paused` or `retired`; `review` is the date the order is next re-read.
  Below the frontmatter, one prose section per theme keeps the owner's words with date and source.
- **Order.** Rank 1 is the most important. The order is the owner's and is read by people; it is not a key of pull
  order. A goal names at most one theme through `work-item`, and that fact is optional.
- **Who writes.** Whichever session the owner is speaking to, writing only the owner's words with their date and source.
  The file holds no operational order: operating orders stay in `plans/standing-orders.md`, which points to the file
 .
- **Where.** The path is never built by hand: `fgos convention path --kind strategic-themes --slug x` answers it. No
  new verb reads or writes the file.

## 4. Ownership boundary

### Owns

- The shape of the strategic theme list and the rules above.
- The statement of the project's vision and mission levels, by pointer.

### Must not own

- Goal records, their facts and the `fgos backlog` door (`work-item`).
- Pull order and ceiling checks (`supervision`).
- Operating orders to the secretary and supervisor.

## 5. Decision history

- 2026-12-20, the owner-settled discussion `ds-paus4buons` (answered q-yjcuoi2crm = A): a new core component `project-direction` owns vision,
  mission and strategic themes with their order; goals stay wholly in `work-item`.
- 2026-12-20: six themes in the order GA, GB, GC, GD, GF, GE, in one prose file with a machine-readable list at its head.
