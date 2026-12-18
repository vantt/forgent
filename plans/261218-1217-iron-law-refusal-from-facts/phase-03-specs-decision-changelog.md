# Phase 3: Specs, decision and changelog say the refusal is gone

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: Outcome, D1 to D5, acceptance criterion 4, and
  `reports/measure-261218-1217-iron-law-before.md`.
- `docs/platform/human-gate/spec.md` (section 1 lines 46-47, section 3 lines 77-78, section 6 lines 125-146,
  section 8 lines 202-205, section 12 decision history), `docs/platform/land/spec.md:66` (`LandCommand`).
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:63-68` (RUL34, RUL37, RUL64),
  `docs/platform/runner/spec.md:97` and `docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md:40` (entity row 10,
  the Iron Law verdict), `docs/platform/runner/subcomponents/h-2e032393add1/spec.md:37` (the class note), and
  `docs/platform/runner/decisions/h-36d872fbb0e5.md` (its decision history); `docs/platform/governance.md` (decision
  scope to holder table).
- The documentation write door: `fgos doc locate`, the shared `write-door.md` fragment.

## Footprint

`docs/platform/human-gate/spec.md`, `docs/platform/land/spec.md`, `docs/platform/runner/spec.md`,
`docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`, `docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md`,
`docs/platform/runner/subcomponents/h-2e032393add1/spec.md`, `docs/platform/runner/decisions/h-36d872fbb0e5.md`,
`docs/decisions/index.md`, the three `docs/knowledge/*iron-law*` directories named in `plan.md`,
`changelog.d/261218-1217-iron-law-refusal-from-facts.md`.

The implement skill is phase 4's; the runner operations doc and `h-ce5b9771a26a` describe the deleted `approve` and
stay as they are (`plan.md`, Non-goals).

## Steps

1. Mint the decision id: `fgos identity mint d-adr --json` (host step of `plan.md`). Write its narrative in the runner
   decision history (`h-36d872fbb0e5.md`): it supersedes RUL34, the Iron Law half of RUL37 and RUL64, with the
   measure as evidence, D1 to D4 as the decision and owner answer A on q-wb6tznw64v as its approval. Mark the three
   rules superseded in `h-6979005beaf7/spec.md`, pointing at the new id, in the form RUL35 already uses there ("ĐÃ BỊ
   THAY bởi ..."); do not rewrite their text.
2. Runner entity row 10 in `runner/spec.md` and `h-02842f76ffd2/spec.md`: mark the Iron Law verdict retired with the
   new id. `h-2e032393add1/spec.md:37`: the class note says the `iron-law` class is now only a high-risk class.
3. Human-gate spec: section 1 drops the Iron Law from what the component hands off; section 3 drops the `ironLaw.level`
   sentence; section 6 drops `ironLaw` from the class shape and replaces the retired Node module list of the
   `iron-law` row with the live patterns of `.fgos/config.yaml`; section 8 says the land asks merge consent only; add
   one decision-history entry citing the new id.
4. Land spec: `LandCommand` loses `acknowledge_iron_law`.
5. Put a dated "Current state" banner, in the form other knowledge notes use, on each of the three Iron Law notes:
   the land no longer refuses, failing-test-first is the implement skill's step, cite the new id.
6. Run `fgos decision-index` to regenerate `docs/decisions/index.md`.
7. Write `changelog.d/261218-1217-iron-law-refusal-from-facts.md` per `changelog.d/README.md`: `fgos land` no longer
   refuses `iron-law-unacknowledged`, `--acknowledge-iron-law` is gone, `fgos config check` and `fgos doctor` name a
   left-over `ironLaw` key as retired.

## Verify

`fgos decision-index` leaves no diff; `fgos doc locate "Iron Law land refusal"` returns the human-gate spec;
`rg -n "acknowledge-iron-law" docs/platform/human-gate docs/platform/land docs/platform/runner/spec.md docs/platform/runner/subcomponents/h-6979005beaf7`
prints nothing; `node scripts/check-decision-citation-drift.mjs` reports no new drift on the edited specs (a miss
here reached the land twice last week: `reports/evidence-261218-1530-implement-quality-failures.md` F5);
`fgos coding verify --base <plan branch>` is green.

## Rollback

Revert the phase commit on the plan branch; the minted id stays unused and is named as such in the closing report.
