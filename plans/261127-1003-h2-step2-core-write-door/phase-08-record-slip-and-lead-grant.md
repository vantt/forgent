---
phase: 8
title: "The writer hands in a record slip; the lead records it"
status: draft
dependencies: [5]
---

# Phase 8: the writer hands in a record slip; the lead records it

Decision D11 (owner, 2026-12-27): the writer fills in the record, the lead checks it, may correct it, and records it after
the land. What the writer left out becomes friction, so the next writer does not leave it out.

## Inputs

- `domains/coding/skills/fgos-coding-knowledge/SKILL.md`: today it tells the writer to commit and then attest. A worker of
  `coding/retro` can do neither: the runner commits, and attest reads the main checkout's HEAD.
- `domains/coding/task-specs/compound-learn.md`: its output is a one-line verdict, with no slip.
- `core/skills/_shared/write-door.md` steps 5 and 8: the locate file and the arguments of both verbs. It stays as it is; a
  writer that lands its own work still follows it.
- `packages/session-host/contracts/head-permissions.v1.json`: the rows of the lead, and `cageReads`.
- `core/skills/_shared/friction-capture.md`.

## Footprint

The two permission files, the knowledge skill with its three generated copies, the task-spec, and one changelog fragment
(the phase table in `plan.md` has the paths).

## Steps

1. **Grant.** Add `knowledge attest` and `knowledge handoff` as `allow` rows of the lead. Both verbs open files named by
   flags (`--locate-file`, `--material-file`), so give them the same treatment `cageReads` gives `workflow propose`. Extend
   the lead cases of `packages/session-host/rust/tests/permissions.rs`; a planner still gets `ask`.
2. **Slip.** In the skill, define one JSON file per claim, at the path the brief names inside the worker's write scope:
   - `captureId`, `claim`, `decision` (`grow`, `create` or `no-place`), and `docPath` for `grow`;
   - `locate`: the content of the locate file (`query`, `candidates` with `why_not`, `mentions` with `handling`);
   - `material`, and the `title`, `why`, `doneWhen` and `area` of the request row, for `create` and `no-place`;
   - `corrections`: empty when the worker hands it in.
3. **Worker text.** In the skill and the task-spec: write the evidence line and its slip together, and do not commit or
   attest. A claim without a complete slip is not finished. A claim whose carrier is outside the registry needs no slip; the
   report names the section (D3).
4. **Lead text.** In the skill: before the land, check each slip against the diff and the candidates it names.
   - Something small is missing or wrong: the lead corrects it on the spot, after reading the document the slip speaks of.
     It does not hand small work back, because the extra round costs more than the correction.
   - The work itself has to be done again (no slip at all, the wrong unit grown, a claim the plan does not support): it goes
     back to the worker once, with everything wrong named in one message.
   - Never fill a field by guessing.
   - List each correction in `corrections` as `{field, was, why}`.
   - After the land, open the request row where one is needed, then run attest or handoff from the slip.
5. **Friction text.** In the skill: for each corrected or missing slip, the lead records one friction, following
   `friction-capture.md`:
   `fgos friction record --subject run:<worker run id> --kind missing --layer skill --error-class knowledge-record-incomplete --disposition advisory --producer lead --ref plan:<dir> --detail-stdin`.
   The detail holds the lesson (which fields, what the worker wrote instead, the likely cause) and the practice the lead saw
   that would have prevented it. The lead does not change the skill itself; that is later work, done from these records. One
   signature for all of them, so `fgos friction rank` counts them together.
6. Run `npm run build:skills` and add the changelog fragment.

## Verify

```bash
cargo test -p fgos-session-host
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills
fgos coding verify --base main --worktree <path>
```

## Rollback

Revert the commit. The lead loses the two rows and the skill returns to its old text; nothing else depends on them.
