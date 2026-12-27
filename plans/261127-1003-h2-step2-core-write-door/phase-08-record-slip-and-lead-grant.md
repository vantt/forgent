---
phase: 8
title: "The writer hands in a record slip; the lead records it"
status: draft
dependencies: [5, 10]
---

# Phase 8: the writer hands in a record slip; the lead records it

Decision D11 (owner, 2026-12-27): the worker does its whole job, record included. The lead checks it, corrects small things
on the spot, records it after the land, and writes down the lesson. Improving the skill from the lessons is later work.

## Inputs

- `domains/coding/workflows/retro.yaml`: its activity waits for `plan-done`, which nothing reaches.
  `domains/coding/workflows/discover.yaml` has the working form (`request-received`).
- `domains/coding/skills/fgos-coding-knowledge/SKILL.md`: today it tells the writer to commit and then attest. A worker of
  `coding/retro` can do neither: the runner commits, and attest reads the main checkout's HEAD.
- `domains/coding/task-specs/compound-learn.md`: it takes a `delivered` item and answers with a one-line verdict.
- `core/skills/_shared/doc-writer-door.md` (named `write-door.md` before phase 10) steps 5 and 8: the locate file and the arguments of both verbs. It stays as it is; a
  writer that lands its own work still follows it.
- `packages/session-host/contracts/head-permissions.v1.json`: the lead's rows. `packages/session-host/rust/src/forwarder.rs`:
  `read_patch_file`, `stage_patch`, `check_config_patch`.
- `core/skills/_shared/friction-capture.md`.

## Footprint

The row of phase 8 in `plan.md`.

## Steps

1. **Make `coding/retro` runnable.** Replace the milestone `plan-done` by `request-received` (reached at intake) in its
   milestones, the entry of `compound-learn` and the decision. Rebuild `domains/coding/compiled.json` with
   `fgos workflow compile`. Extend `apps/fgos/tests/workflow_verbs.rs`: a case opened with a request accepts
   `compound-learn`. `cleanup.yaml` has the same fault and is not this plan's: open a backlog row for it.
2. **Grant, without opening the host's files.** Add `knowledge attest` and `knowledge handoff` as `allow` rows of the lead.
   Both verbs open the files named by `--locate-file` and `--material-file`, and handoff stores the material. So the window
   treats those flags as it treats the file of `config patch`: a plain project-relative path outside `.fgos`, no symlink, a
   size limit, and the host gets a private copy of the bytes that were checked. Each file flag may appear once, as `--flag x`,
   because the verbs take the last of repeated ones; the host already refuses `--flag=x`. Make the existing functions general; do not write a second
   check. Handoff has two files and the window stages one today, so the plan it returns lists every staged file and
   `packages/run-supervisor/rust/src/head_request.rs` removes them all after the host answers, also when it fails. State the
   rule in the `matching` text of the contract and in `head-request.v1.json`, and add the two verbs to the verb table of
   `docs/platform/session-host/spec.md`. Tests: the lead is allowed and a planner still
   gets `ask` (`permissions.rs`); an absolute path, `..`,
   `.fgos`, a symlink and a repeated flag are refused (`forwarder.rs`); no copy is left behind
   (`head_request.rs`).
3. **Slip.** In the skill, define one directory per claim, at the path the brief names inside the worker's write scope:
   - `slip.json`: `captureId`, `claim`, `decision` (`grow`, `create` or `no-place`), `docPath` for `grow`, the names of the two
     files below, and for `create` and `no-place` the `title`, `why`, `doneWhen` and `area` of the request row.
     `corrections` is empty when the worker hands it in.
   - `locate.json`: exactly the locate file of the door (`query`, `candidates` with `why_not`, `mentions` with `handling`), the same
     object a ticket of phase 13 holds in `locate`. An evidence line is under the 40-word threshold, so it needs no ticket.
   - `locate-answer.json`: the raw answer of every `fgos doc locate --json` call for this claim, `partial`, `truncated` and
     `missedBySearch` included. The measurement reads these files.
   - `material.md`: the drafted paragraph, for `create` and `no-place`.
4. **Worker text.** In the skill and the task-spec: the input is a `done` plan (its directory, closing report and frictions).
   Write the evidence line and its slip together, and do not commit or attest. A claim without a complete slip is not
   finished. A claim whose carrier is outside the registry needs no slip; the report names the section (D3).
5. **Lead text.** In the skill: before the land, check each slip against the diff and the candidates it names.
   - Something small is missing or wrong: the lead corrects it on the spot, after reading the document the slip speaks of.
     It does not hand small work back, because the extra round costs more than the correction.
   - The work itself has to be done again (no slip at all, the wrong unit grown, a claim the plan does not support): it goes
     back to the worker once, with everything wrong named in one message.
   - Never fill a field by guessing. List each correction in `corrections` as `{field, was, why}`.
   - After the land, open the request row where one is needed, then run attest or handoff from the slip.
   - For each corrected or missing slip, and each one sent back, record one friction, following `friction-capture.md`:
     `fgos friction record --subject run:<worker run id> --kind missing --layer skill --error-class knowledge-record-incomplete --disposition advisory --producer lead --ref plan:<dir> --detail-stdin`.
     The detail holds the lesson (which fields, what the worker wrote instead, the likely cause) and the practice the lead saw
     that would have prevented it. The lead does not change the skill itself; that is later work, done from these records.
     One signature for all of them, so `fgos friction rank` counts them together.
6. **The worker's shell.** Find out whether the tool list of a persona limits a unit run (`text_list(data.get("tool-scope"))` in
   `apps/fgos/src/wiring/unit_run_host/persona.rs` and where its `tools` go). If it does, add Bash to
   `core/agents/docs-manager.yaml` (its copy under `.claude/agents/` is not tracked)
   and update `packages/agent-start-context/goldens/agent-file/docs-manager.md`, which its golden test compares. If it does not, change nothing and say so in the phase report.
7. **True status.** In the build order of `docs/platform/documentation/spec.md` section 4, the row of step 2 says what is so: built,
   measurement open. Then run `npm run build:skills` and add the changelog fragment.

## Verify

```bash
cargo test -p fgos-session-host
cargo test -p fgos-run-supervisor
cargo test -p fgos-agent-start-context
cargo test -p fgos --test all workflow_verbs
fgos workflow show coding/retro
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills
fgos coding verify --base main --worktree <path>
```

## Rollback

Revert the commit, then activate a release that carries the revert: the permission table is compiled into the host, so the
grant holds until then and until running heads have rotated. Attest and handoff events already written stay in the ledger. The
skill returns to its old text and `coding/retro` stops at its entry again; nothing else depends on them.
