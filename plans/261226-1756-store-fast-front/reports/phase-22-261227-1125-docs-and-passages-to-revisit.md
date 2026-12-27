# Phase 22: what was documented, and what to revisit after phases 19-21

The documents describe main at `4b617278b9` (phases 1-18 and 24). Decision: `D-ADR0105`.

## Revisit after phase 19 (git pace)

| Place | What it says now | Why it will change |
|---|---|---|
| `docs/platform/store/spec.md` header `Implementation`, §18 "Not built" | paced push, carrying and durable-place switch are not built | built |
| store spec §17 Triggers | seal by age and at writer exit; publish child on `store.sync.intervalSec`, `linkDownIntervalSec` | push by age of single-copy data, commit at push time, no timed fetch while all reachable |
| store spec §11 | only this clone's own writers are pushed | pushing for an absent clone |
| store spec §5, §11 | a ledger's durable place comes from its declaration only; `store.ledgers` not applied | switching by config |
| store spec §17 Configuration | which keys are read and which only validated | `seal.coalesceSec`, `sync.paceByCopies`, `aloneIntervalSec`, `linkDownAfterSec`, `ledgers` |
| store spec §18 last limits | a dead or rebuilt clone keeps the faster pace | pace rules |
| store spec §1 | "git receives batches" | check the wording against the built batching |
| `docs/platform/questions/spec.md` §on the store ("git at the Store's next seal and push") | current cadence | push cadence |
| `docs/platform/agent-mailbox/spec.md` cross-machine "Limit" bullet | fetch at `store.sync.intervalSec` | pace |
| `docs/platform/supervision/spec.md` notices ("once its event is pushed") | `question-answered` follows a push | not changed by phase 22; re-check |
| `docs/platform/message-bus/spec.md` §1, §2 "pace of git" | unchanged wording | check against the new pace |

## Revisit after phase 20 (floors and retention)

| Place | What it says now |
|---|---|
| store spec §13 | no program places a floor, nothing is pruned |
| store spec §14 "The old files stay" | the 30-day deletion is called by nothing |
| store spec §10 | catch-up is by numbers only |
| store spec §9 | a floor is mentioned only as a fold start |
| store spec §18, header | floors, pruning, old-file deletion not built |

## Revisit after phase 21 (status and lost writers)

| Place | What it says now |
|---|---|
| store spec §17 verb table | no `events declare-lost`; `export` needs no bound |
| store spec §17 `events status` row | no link delay, switch conditions |
| store spec §10 "What the link measures" | kept beside the database, not shown |
| store spec §17 Doctor | `store-incidents` is a pointer row; on main it can still fail |
| store spec §18 | a writer cannot be declared lost, export unbounded |
| `packages/store/contracts/result-codes.v1.json` | check new codes are linked from §6 |

## Documentation debts found and not closed here

- `core/instructions/platform-operating-laws.md` still lists L3 under its old name, and so do the generated `AGENTS.md`
  block and `.fgos/instructions/effective/rules.json`. Changing it needs the rules compiled by a host; the L3 section it
  links to now carries the D-ADR0105 note.
- `packages/component-authority/model/components.yaml`, component `store`: meaning and summary still say sealing into
  git objects. The owner rows of `docs/platform/README.md` and the system overview are rendered from it.
- `docs/platform/git/spec.md`: passages about the combined add-on linking `fgos-store` outside section 4 (topology
  decision Q1, section 4 proofs) still read as before phase 12.
- `core/skills/**` was not changed.
