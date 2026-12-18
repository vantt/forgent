---
contract: plan-v1
title: "A coach head the supervisor starts, reading ready observe views, transcripts and memory, with private detail kept off git"
status: done
priority: P2
blockedBy:
  - 261125-1125-orchestration-skeleton-players
footprint:
  - plans/261122-2110-coach-agent-and-observe-views/**
  - packages/observe/rust/src/friction.rs
  - packages/observe/rust/src/friction_cli.rs
  - packages/observe/rust/src/private_detail.rs
  - packages/observe/rust/src/lib.rs
  - packages/observe/rust/friction-kinds.json
  - packages/observe/rust/src/sources/transcript_citations.rs
  - packages/observe/rust/src/sources/mod.rs
  - packages/observe/rust/transcript-citation-kinds.json
  - packages/observe/rust/tests/all.rs
  - packages/observe/rust/tests/coach_views.rs
  - packages/observe/rust/tests/fixtures/coach-views/**
  - packages/observe/rust/tests/transcript_citations.rs
  - packages/observe/rust/tests/fixtures/transcript-citations/**
  - packages/observe/contracts/owner-signals.v1.json
  - apps/fgos/src/wiring/observe_query.rs
  - apps/fgos/src/wiring/observe_declarations.rs
  - apps/fgos/src/wiring/owner_reaction_hook.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/main.rs
  - apps/fgos/tests/all.rs
  - apps/fgos/tests/owner_reaction_hook.rs
  - core/watcher/definitions/coach-due.query.json
  - core/watcher/definitions/coach-due-floor.query.json
  - core/config-standard/coach.yaml
  - core/config-schema/coach.schema.yaml
  - packages/config/rust/src/bundle.rs
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/supervision/rust/tests/definitions.rs
  - packages/supervision/rust/tests/fixtures/definitions/coach-due/**
  - packages/supervision/rust/tests/fixtures/definitions/coach-due-floor/**
  - core/agents/coach.yaml
  - core/skills/fgos-coach/**
  - core/coach/**
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/_shared/friction-capture.md
  - core/instructions/record-friction-and-metrics.md
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - test/live/coach-run.live.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/distribution/contracts/agent-hooks.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/distribution/rust/src/agent_hooks.rs
  - packages/distribution/rust/tests/goldens/**
  - apps/fgctl/tests/goldens/**
  - docs/platform/observe/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/reading-map.md
  - changelog.d/261218-0100-coach-and-private-detail.md
  - .agents/skills/**
  - .claude/skills/**
  - .claude/agents/**
  - plugins/fgOS/skills/**
base: a47fadb46fd6acf506434e7136436da40b3a6404
source:
  - plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md
  - p-kmavlfevvu
created: 2026-11-22
---

# A coach head fed by observe views, transcripts and memory

Answers the settled discussion `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md` (its six
decisions, inheriting the coach scope and hand-off settled in `ds-cfsfcbknl6`) and backlog row `p-kmavlfevvu`,
including the row's note of 2026-11-26: the coach also reads owner answers as precedents.

Refreshed on 2026-12-18 against `a47fadb46f`. What changed since 2026-11-22 and why each phase was rewritten:
[reports/planner-261218-0059-refresh-facts.md](reports/planner-261218-0059-refresh-facts.md). Nothing of the coach
was built in between; no phase was delivered or became obsolete.

## Outcome

When unsettled friction piles up (one signature reaches 3 records) or a week passes with any unsettled friction and
no coach run, the watcher raises `coach-due` and the supervisor starts exactly one coach head (`head:coach-<handle>`).
The coach reads ready-made views, so it never composes a query to fetch its data. It picks at most 3 problems ranked by
the goal they hurt (the goal compass: goals come only from written sources, ranked by the fixed priority order), and
diagnoses each from the views, the owner's past answers, the session transcripts and the heads' memory stores. It
writes one report. Every change it proposes is a reviewable new version, never an in-place edit. Small instruction or
memory text goes to the owner as one batched question. Anything else goes to the supervisor as an evidenced problem,
which becomes a backlog row. The coach settles the frictions that were filed and, on its next run, reports each
signature's count before and after.

Any producer can write friction whose detail holds private text (people's words, transcript excerpts, credentials in
output). The record keeps only ids and the signature; the text goes to a local store that ignores itself in git, in
every project that uses fgOS. The owner-reaction hook is one such producer, with no special store, view or coach
logic.

## Acceptance criteria

1. [core] A fixture store with one signature at the threshold makes `coach-due` answer exactly one row, a store whose
   frictions are settled by subject or by signature answers none, and so does a store where a coach head started
   inside `coach.minGapHours`: `cargo test -p fgos-supervision --test all definitions`. Phase 1.
2. [core] The persona `coach` exists with its grant and rows, and `fgos can-i` answers `allow` for its read and settle
   verbs and `deny` for every write it must not make (backlog writes, `land --branch`):
   `cargo test -p fgos-session-host --test permissions`. Phase 2.
3. [core] Every coach view answers on a fixture store and is held on name (with its version) and row shape, and every
   reused definition answers or returns a named `unmeasured`: `cargo test -p fgos-observe --test all coach_views`.
   Phases 4 and 5.
4. [core] A friction recorded with `--private-detail` leaves no byte of its detail under `.fgos/observe/records/`,
   the text is readable through `fgos friction show`, and `git check-ignore .fgos/observe/private/<writer>.jsonl`
   matches in a fresh repository: `cargo test -p fgos-observe --lib private_detail`. Phase 3.
5. [core] The owner-reaction hook records one friction for "khoan, cái này là gì" with layer `owner-communication`
   and no owner words in `.fgos/observe/records/`, records none for a neutral prompt, and exits 0 with empty stdout
   when the store is unwritable: `cargo test -p fgos --test all owner_reaction_hook`. Phase 6.
6. [core] A citation source answers one record per cited needle with no transcript text, and stops at
   `coach.transcriptScanMaxBytes` with a health note: `cargo test -p fgos-observe --test all transcript_citations`.
   Phase 5.
7. [core][live-proof: lead] A coach run on a fixture project writes one report with at most 3 proposals, each citing
   its goal and source line, the fixture's private phrase is absent from the report, and the run ends within its
   budget: `node --test test/live/coach-run.live.mjs` (spends model tokens; run once on the activated release).
   Phases 2 and 7.
8. [debt-ok] The coach analyses transcripts one by one and proposes a new version of a memory store, with a duplicate
   merged and a contradiction marked with both sources and dates, the input store byte-identical afterwards. Needs
   owner answer Q1; with Q1's default the plan closes and this stays named debt. Phase 5.
9. [core] The closing gate shows no new red against the branch point: `fgos release check --worktree <path>`, and a
   `changelog.d/` fragment names the coach, its config keys, the private detail flag and the hook. Phase 7.

## Non-goals

- The communication standard itself (done in `261122-1950-owner-communication-standard`). This plan uses its
  `owner-communication` friction layer and its reaction-signal table.
- A SQLite projection with SQL views. It is reopened only when the coach records enough `coach-query-gap` frictions.
- Reviving the work-item retrospective loop (tsk-1lv, `a670be686`).
- Owner-reaction hooks for Codex and other CLIs. They come later, each through its own adapter.
- The managed Claude Dreams service. Only its pattern is used.
- The coach writing goals, editing live rules or memory in place, or writing the backlog.
- A new record kind for coach proposals: the outcomes view reads question and friction records that already exist.

## Prior art (reused and missing)

- **Reused:** the watcher's definition-to-event-to-supervisor door and the supervisor skill's event sections (the
  `question-answered` successor start is the model). The named-query door (`fgos metrics query --def`). Friction on the
  record contract and its settle projection `UnsettledSource` (`packages/observe/rust/src/friction.rs`), today used
  only by `friction rank`. The question records (`packages/questions/rust/observe-kinds.json`) and
  `fgos questions --answered --json`. The transcript reader `packages/observe/rust/src/sources/claude_transcripts.rs`
  and `transcript_records.rs`. The head permission table and its owning tests. The native hook pattern of
  `decision-question` (`febe22b011`) and the Rust hook table `agent_hooks.rs`. The dropped owner-reaction phase
  (`c61de4c1c`, `plans/261122-1751-owner-communication-standard/phase-02-capture-owner-reaction.md`). `instruction-audit`
  for the always-loaded rule review.
- **Missing:** a coach persona, skill and trigger; the unsettled projection as a query source; the coach views; a
  private detail store; a citation source for rules and memories.
- **Considered and not used:** the periodic review door (`review-due` with action `start-review`, a read-only Unit
  run). It fits a stateless reviewer, not a head that asks the owner and settles friction; the settled decision is a
  head.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Unsettled friction served as record source of kind `fgos.friction.unsettled` | observe | survivor: `UnsettledSource` in `packages/observe/rust/src/friction.rs`; the `rank` path reads the same projection |
| `coach-due` and `coach-due-floor` definitions | supervision | data under `core/watcher/definitions/`, no supervision code |
| `coach.*` config keys | config | one new standard file `core/config-standard/coach.yaml` |
| Persona `coach` and its rows | session-host/head-permissions.v1 | data row; persona file `core/agents/coach.yaml` |
| Coach skill and views | observe | definitions under `core/coach/observe/definitions/` |
| Private detail store and `--private-detail` | observe/observe.friction.v1 | at: packages/observe/rust/src/private_detail.rs |
| Transcript citation source | observe | at: packages/observe/rust/src/sources/transcript_citations.rs |
| Owner-reaction hook kind | agent-hook-table | at: apps/fgos/src/wiring/owner_reaction_hook.rs |

## Approach and alternatives

- **Trigger.** Two raised definitions with one row kind `coach-due`: `coach-due` (an unsettled signature reaches
  `coach.signatureThreshold`) and `coach-due-floor` (any unsettled friction and no coach head within
  `coach.floorDays`). Both drop rows while a coach head started within `coach.minGapHours`, so the signatures a run
  raised do not re-raise before their rows are filed. They read kind `fgos.friction.unsettled`, served from the one
  settle projection, because the query grammar's `without ... on` joins only on subject kinds and cannot express
  settle-by-signature. Rejected: copying the settle rule into query clauses (a second settle rule); a timer outside
  the watcher (a second door).
- **Start.** The default action `wake-supervisor`; the supervisor skill starts the coach unless a `head:coach-` role is
  live. Rejected for now: a keeper scheduling source (see Ideas).
- **Grant.** Persona `coach` inherits `head` (questions, `friction record`, `supervisor raise --kind
  coordination-help`, backlog reads). Added rows: `friction resolve` allow; `land` allow refusing `--branch`,
  `--squash`, `--target` and `--footprint`, so it lands only its report by `--paths`; `backlog add|set|link|import|claim`
  deny (the coach never writes the backlog). Writes: `plans/reports`.
- **Views.** Versioned named definitions under `core/coach/observe/definitions/`, the version in the name
  (`friction-hot.v1`), held by one contract test on name and row shape.
- **Private detail.** A boolean `--private-detail` on `fgos friction record`: the detail given by `--detail` or
  `--detail-stdin` goes to `.fgos/observe/private/<writerId>.jsonl` keyed by the record id, the record keeps no
  detail and carries `fgos.friction.detail_ref`. The store creates `.fgos/observe/private/.gitignore` (`*`) on first
  write. Rejected: a line in the root `.gitignore` (covers this repository only, and this repository already ignores
  `.fgos/observe/records/`).
- **Citations.** A record source emitting one `fgos.transcript.citation` per (needle, transcript, first line) for
  rule ids from `.fgos/instructions/effective/rules.json` and memory `name:` slugs, under a byte cap. It runs on the
  host side of the query, so it reads what the host can read.
- **Coach output.** A report at `fgos convention path --kind report --type coach --slug <slug>`, landed once per run
  with `fgos land --paths`. Rule-text proposals go in the report; anything private stays out of it.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Unsettled friction source and coach-due trigger](phase-01-trigger.md) | - | packages/observe/rust/src/friction.rs, packages/observe/rust/friction-kinds.json, apps/fgos/src/wiring/observe_query.rs, apps/fgos/src/wiring/observe_declarations.rs, core/watcher/definitions/coach-due.query.json, core/watcher/definitions/coach-due-floor.query.json, core/config-standard/coach.yaml, core/config-schema/coach.schema.yaml, packages/config/rust/src/bundle.rs, packages/config/contracts/fixtures/repo-differences.v1.json, packages/supervision/rust/tests/definitions.rs, packages/supervision/rust/tests/fixtures/definitions/coach-due/**, packages/supervision/rust/tests/fixtures/definitions/coach-due-floor/** | 1 | draft |
| 2 | [Coach persona, grant, skill and start](phase-02-coach-head.md) | - | core/agents/coach.yaml, core/skills/fgos-coach/SKILL.md, core/skills/fgos-coach/references/goal-compass.md, core/skills/fgos-supervisor/SKILL.md, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/live/coach-run.live.mjs | 1 | draft |
| 3 | [Private detail store](phase-03-private-detail-store.md) | 1 | packages/observe/rust/src/private_detail.rs, packages/observe/rust/src/friction.rs, packages/observe/rust/src/friction_cli.rs, packages/observe/rust/src/lib.rs, packages/observe/rust/friction-kinds.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json | 2 | draft |
| 4 | [Coach views](phase-04-coach-views.md) | 1 | core/coach/observe/definitions/friction-hot.v1.query.json, core/coach/observe/definitions/friction-cases.v1.query.json, core/coach/observe/definitions/friction-by-ref.v1.query.json, core/coach/observe/definitions/fix-effect.v1.query.json, core/coach/observe/definitions/friction-returned.v1.query.json, core/coach/observe/definitions/token-waste.v1.query.json, core/coach/observe/definitions/producer-silence.v1.query.json, core/coach/observe/definitions/coach-outcomes.v1.query.json, core/coach/README.md, core/skills/fgos-coach/references/views.md, packages/observe/rust/tests/all.rs, packages/observe/rust/tests/coach_views.rs, packages/observe/rust/tests/fixtures/coach-views/** | 2 | draft |
| 5 | [Transcript and memory curation](phase-05-curation.md) | 1, 2, 4 | packages/observe/rust/src/sources/transcript_citations.rs, packages/observe/rust/src/sources/mod.rs, packages/observe/rust/transcript-citation-kinds.json, packages/observe/rust/tests/all.rs, packages/observe/rust/tests/coach_views.rs, packages/observe/rust/tests/transcript_citations.rs, packages/observe/rust/tests/fixtures/transcript-citations/**, apps/fgos/src/wiring/observe_query.rs, apps/fgos/src/wiring/observe_declarations.rs, core/coach/observe/definitions/rule-evidence.v1.query.json, core/skills/fgos-coach/references/curation.md | 3 | draft |
| 6 | [Owner-reaction hook, one producer](phase-06-owner-reaction-hook.md) | 3 | packages/observe/contracts/owner-signals.v1.json, apps/fgos/src/wiring/owner_reaction_hook.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/routing.rs, apps/fgos/src/main.rs, apps/fgos/tests/all.rs, apps/fgos/tests/owner_reaction_hook.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/distribution/contracts/agent-hooks.v1.json, packages/distribution/contracts/doctor-registry.v1.json, packages/distribution/rust/src/agent_hooks.rs, packages/distribution/rust/tests/goldens/**, apps/fgctl/tests/goldens/**, docs/platform/packaging-distribution/spec.md | 3 | draft |
| 7 | [Integrate, docs and gate](phase-07-integrate-docs-and-gate.md) | 1, 2, 3, 4, 5, 6 | core/skills/fgos-coach/SKILL.md, core/skills/_shared/friction-capture.md, core/instructions/record-friction-and-metrics.md, test/live/coach-run.live.mjs, docs/platform/observe/spec.md, docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/reading-map.md, changelog.d/261218-0100-coach-and-private-detail.md, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/** | 4 | draft |

Waves (parallel worktrees need disjoint footprints):

- **Wave 1:** phases 1 and 2. Phase 1 is Observe, config and watcher data; phase 2 is persona, permission data and
  skill text. No shared file.
- **Wave 2:** phases 3 and 4, both after phase 1. Phase 3 owns `friction.rs`, `friction_cli.rs`, `friction-kinds.json`
  and the command contracts, and keeps its proofs inline in `private_detail.rs`, so it does not touch
  `tests/all.rs`. Phase 4 owns the view files and the only `tests/all.rs` edit of the wave.
- **Wave 3:** phases 5 and 6. Phase 5 owns the citation source, `observe_query.rs`, `observe_declarations.rs`, the
  Observe `tests/all.rs` and `coach_views.rs` (adds its U14 row). Phase 6 owns the hook, `routing.rs`, `main.rs`,
  `wiring/mod.rs`, the `apps/fgos` `tests/all.rs`, the command contracts and the hook table. Text curation in phase 5
  waits on Q1; its count-based part does not.
- **Wave 4:** phase 7, alone: docs, the changelog fragment and the generated surfaces (`npm run build:skills`, never
  hand-merged). Phase 2 may rebuild the surfaces on its own branch for the live probe but never lands them.

Hot files with one writer per wave: `friction.rs` and `friction-kinds.json` (phase 1, then 3), `observe_query.rs`
and `observe_declarations.rs` (phase 1, then 5), Observe `tests/all.rs` (phase 4, then 5), the command contracts
(phase 3, then 6), `core/skills/fgos-coach/SKILL.md` (phase 2, then 7).

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| sandbox probe of a real coach head (phase 2) | fgos session start coach --name probe | supervisor |
| stop the probe head (phase 2) | fgos session stop coach --name probe --reason probe-done | supervisor |
| live coach run on the activated release (phase 7) | fgos session start coach --name live-proof | supervisor |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| new head persona `coach` with a socket, `friction resolve` and a `land --paths` row | settled in ds-abplbwphmm (owner, 2026-11-22: the supervisor starts one coach head); a `q-` id is to be minted before `ready` |
| private store `.fgos/observe/private/` outside git | settled in ds-abplbwphmm (owner, 2026-11-22: private text never in a git-tracked file); a `q-` id is to be minted before `ready` |
| a hook that reads every owner prompt (UserPromptSubmit) | settled in ds-abplbwphmm (owner 20:43: the owner-reaction hook is one producer); a `q-` id is to be minted before `ready` |
| coach sandbox reads of transcripts and memory, and a writable drafts directory | Q1, below, not yet asked |

### Split
Split into the smallest parallel pieces by disjoint footprint (four waves); no staged releases, because each phase is
inert until the next (no coach starts before phases 1 and 2 land, and the views and the hook are data a coach reads).

## Owner questions

**Q1 (to file with `fgos questions ask`; holds only phase 5's text curation and criterion 8).**

Answered 2026-12-18: **A** (q-njdhpfyb64). The grant and the text curation are built by `plans/261218-1003-coach-transcript-read-grant` (backlog p-hap5iekgzn).

- **What is happening.** The coach must read session transcripts and the heads' memory, analyse each transcript on its
  own and propose a new version of a memory store (the settled curation decision). A coach is a confined head. Its
  sandbox hides `~/.fgos/private` and every other private home, which is where Claude transcripts and auto-memory
  live, and keeps `.fgos/` read-only, so it can neither read that text nor write private drafts.
- **Cause.** Confinement was hardened on 2026-11-06 ("an attempt sees only its own login"); the plan of 2026-11-22
  assumed reads a head no longer has.
- **Options.**
  - **A. Narrow read grant for the coach only (recommended).** Read-only binds of this project's transcript
    directories (`<claude config dir>/projects/<encoded project>/`, which also hold its `memory/`), no login files and
    no other project, plus one writable directory `.fgos/observe/private/coach/` for drafts. Cost: the coach reads
    every session's text for this project, including anything a tool printed; one new grant kind in the confinement
    driver and its spec, about one more phase of work.
  - **B. Counts only.** The coach never reads text: it uses citation counts (rule never cited, proposed for deletion)
    and friction; per-transcript analysis and memory curation become named debt. Cost: half of the curation decision
    is deferred; no boundary is widened.
- **Recommendation.** A: it delivers what was settled with the smallest boundary (one project, read-only, one
  persona).
- **Scope.** Only phase 5's text part and criterion 8 wait; every other phase goes on. Default if no answer within the
  standard question window: B, with the text curation recorded as named debt.

The provisional numbers (3 records, 7 days, 24 hours, 3 signatures, 3 proposals) are defaults of the settled trigger
decision, written as config keys and reversed by the coach's own reports. They are not asked.

## Ideas for the owner

- **A keeper source for the coach** instead of a supervisor wake: the keeper already starts planners and leads from
  scheduling records with no wake. Benefit: the coach starts even when no supervisor is alive. Not needed now: a
  coach is not urgent, and the event path exists.
- **Make `.fgos/observe/records/` ignore itself in every project**, as the private store does. Problem: only this
  repository's `.gitignore` ignores it; elsewhere friction detail (redacted for secrets, not for people's words) can
  be committed. Benefit: closes that for every record, not only the opted-in ones.

## Risks and rollback

| Risk | Level | Proof point |
|---|---|---|
| A confined coach cannot run `metrics query --def`, `friction rank` or `questions --answered` from inside its sandbox | medium | Phase 2 step 1 probes each from a real coach head before the skill relies on it; a read that fails becomes a forwarded read row in the same phase |
| The coach-due rows re-raise while the coach's raised signatures wait to be filed | medium | Phase 1's `minGapHours` fixture: a coach head inside the gap answers no row |
| `fgos.head.state` does not carry ended coach heads long enough for the floor rule | low | Phase 1 fixture with a coach head started 8 days ago and one 2 days ago |
| The plan overlaps `261125-1125-orchestration-skeleton-players` on routing, the command contracts, the doctor registry and the supervision spec | medium | `blockedBy` holds the whole plan until that plan is done (owner order) |
| Backlog row `p-kmavlfevvu` reads `done` although nothing was built | medium | The supervisor or secretary corrects the row before admission; a done row can hold the plan at the ceiling check |
| Private text leaks through the coach report | medium | The live test greps the report for the fixture's private phrase |
| Transcript scanning is slow on large transcript roots | medium | Byte cap `coach.transcriptScanMaxBytes`; phase 5 proves the cap stops the scan |

Rollback: each phase is one commit on the plan branch, landed through `fgos land`. Reverting phase 2 removes the
persona, so no coach can start and the rest is inert data. Reverting phase 3 restores plain `--detail` behaviour, and
private store files already written stay on disk under their own ignore file. The single revert path for the whole
plan is to revert its phase commits in reverse wave order.
