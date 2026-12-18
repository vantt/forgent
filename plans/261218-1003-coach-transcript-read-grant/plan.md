---
contract: plan-v1
title: "The coach reads this project's transcripts and memory through a narrow read grant and proposes new memory versions"
status: draft
priority: P3
blockedBy: []
footprint:
  - plans/261218-1003-coach-transcript-read-grant/**
  - packages/execution/engine/src/confinement/policy/resolver.rs
  - packages/execution/engine/src/confinement/policy/workspace_paths.rs
  - packages/execution/engine/tests/confinement_policy.rs
  - packages/execution/engine/tests/confinement_driver.rs
  - packages/execution/contracts/confinement-policy/policy.v1.json
  - packages/execution/contracts/confinement-policy/resources.v1.json
  - packages/observe/rust/src/sources/claude_transcripts.rs
  - packages/observe/rust/src/private_detail.rs
  - docs/platform/agent-confinement/spec.md
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/tests/permissions.rs
  - packages/execution/engine/src/transport_round/session_attempt.rs
  - packages/execution/contracts/transport-round/session-attempt.v1.json
  - packages/execution/engine/tests/transport_round.rs
  - apps/fgos/src/wiring/head_session/start.rs
  - apps/fgos/src/wiring/unit_run_host/session_attempt.rs
  - docs/platform/session-host/spec.md
  - packages/observe/rust/src/sources/transcript_citations.rs
  - packages/observe/rust/tests/transcript_citations.rs
  - packages/observe/rust/tests/fixtures/transcript-citations/**
  - apps/fgos/src/wiring/observe_query.rs
  - core/skills/fgos-coach/SKILL.md
  - core/skills/fgos-coach/references/curation.md
  - core/agents/coach.yaml
  - docs/platform/observe/spec.md
  - test/live/coach-run.live.mjs
  - changelog.d/261218-1003-coach-transcript-read-grant.md
  - .agents/skills/**
  - .claude/skills/**
  - .claude/agents/**
  - plugins/fgOS/skills/**
source:
  - p-hap5iekgzn
  - plans/261122-2110-coach-agent-and-observe-views/plan.md
  - plans/261122-2110-coach-agent-and-observe-views/reports/debt-261218-0409-text-curation.md
created: 2026-12-18
---

# The coach reads this project's transcripts and memory, read-only, and proposes new memory versions

Answers backlog row `p-hap5iekgzn`, the named debt of plan `261122-2110-coach-agent-and-observe-views` (criterion 8,
`reports/debt-261218-0409-text-curation.md`). That plan's owner question Q1 was answered **A** by the owner in chat
on 2026-12-18 10:02: a narrow read grant for the coach persona only, read-only binds of this project's transcript
directories (`<claude config dir>/projects/<encoded project>/`, which hold its `memory/`), no login or credential file,
no other project, plus one writable directory `.fgos/observe/private/coach/` for drafts. A new plan, not an extension:
the old plan is `done` and this one has a different footprint (confinement).

Related: `p-hytojcrndt` (live proof that a coach session runs confined on the activated release). One live coach run on
the activated release can prove both that row and criterion 7 here; the lead says so in its closing report.

## Outcome

A coach head starts with one more grant than any other head: every Claude transcript directory of this project and of
its worktrees, in every Claude config directory of the machine, is bound read-only at its own path, and
`.fgos/observe/private/coach/` is bound writable. Nothing else of a login store is visible (no `.credentials.json`, no
other project's directory). No other persona gets the grant; it is data on the coach's row of the head permission
table.

Inside its sandbox the coach's `fgos metrics query` sees the same transcripts the host sees, so `rule-evidence.v1`
counts are evidence there too. The coach then curates by text: it reads at most `coach.maxTranscriptsPerRun`
transcripts that cite the rules and memories it chose, analyses each one on its own (followed, ignored or
contradicted), runs one consolidating pass, and writes a proposed new version of the memory store under
`.fgos/observe/private/coach/<run>/`, duplicates merged and contradictions marked
`CONFLICT: A says ... (source, date); B says ... (source, date)`. The input store is never modified, the report cites
only paths and line numbers, and the proposal reaches the owner through the batched question of `SKILL.md` step 6.

## Acceptance criteria

1. [core] A session launch whose grant carries `project-transcripts` resolves one read-only bind per transcript
   directory of the project and its worktrees under each Claude config directory (every login store with a
   `projects/` directory, and `<home>/.claude`), binds no other project's directory and nothing else of a store,
   orders those binds after the machine-private masks, binds `<fgosDir>/observe/private/<drafts>` read-write with the
   private store's `.gitignore` in place, and sets `FGOS_TRANSCRIPT_CONFIG_DIRS`; a launch without the grant resolves
   none of it; a drafts name that is not a plain name, or a path step that is a symlink, is refused
   `confinement-grant-invalid`: `cargo test -p fgos-execution-engine --test confinement_policy project_transcripts`.
   Phase 1.
2. [core] In a real bwrap sandbox under the grant, a bound transcript file reads, the store's credential file beside
   `projects/` does not, a write into the transcript directory fails and a write into the drafts directory succeeds:
   `cargo test -p fgos-execution-engine --test confinement_driver project_transcripts`. Phase 1.
3. [core] Only the `coach` persona's cage carries the transcripts grant (with drafts name `coach`); every other
   persona's cage has none; `config explain` is `allow` for the coach: `cargo test -p fgos-session-host --test
   permissions`. Phase 2.
4. [core] A head start of the coach puts the grant into the session attempt request and `requirement_of` turns it into
   one required `project-transcripts` grant; a head without it gets none:
   `cargo test -p fgos-execution-engine --test transport_round a_heads_requirement` (vectors in
   `session-attempt.v1.json`) and `cargo test -p fgos --bin fgos head_session`.
   Phase 2.
5. [core] With `FGOS_TRANSCRIPT_CONFIG_DIRS` naming two config directories, each holding a fixture transcript and
   memory file of the project, citations count both; without it the source reads the one directory it reads today:
   `cargo test -p fgos-observe --test all transcript_citations`. Phase 3.
6. [core] `core/skills/fgos-coach/references/curation.md` carries the text curation procedure (per-transcript analysis,
   one consolidating pass, a memory version with `CONFLICT:` marks under `.fgos/observe/private/coach/<run>/`, at most
   `coach.maxTranscriptsPerRun` transcripts read through `fgos config explain coach.maxTranscriptsPerRun --json`) and
   no longer its "Not done" section: `rg -n 'maxTranscriptsPerRun' core/skills/fgos-coach/references/curation.md`
   answers a line and `rg -c 'Not done: reading transcript' core/skills/fgos-coach/references/curation.md` answers
   none. Phase 3.
7. [core][live-proof: lead] On the activated release, a coach run on a fixture project whose transcripts hold a
   duplicate memory pair, a contradiction and a private phrase writes a memory version under the fixture's
   `.fgos/observe/private/coach/<run>/` with the duplicate merged and the contradiction marked `CONFLICT:` with both
   sources and dates, leaves the input memory directory byte-identical, reads no more transcripts than the fixture's
   `coach.maxTranscriptsPerRun`, and keeps the private phrase out of its report:
   `FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs` (spends model tokens). Phase 4.
8. [core] The confinement, session host and observe specs state the grant and the curation, a `changelog.d/`
   fragment names them, the generated skill surfaces are rebuilt, and the closing gate shows no new red against the
   branch point: `fgos release check --worktree <path>`. Phase 4.

## Non-goals

- Transcripts of other agent CLIs (Codex, omp, pi, agy). Only Claude Code's `projects/<encoded project>/` layout is
  bound; another CLI's transcripts come through its own adapter later.
- Any other persona reading transcripts, and any read of another project's transcripts or of a login file.
- The coach writing a memory store, a rule or the backlog. It proposes versions; the owner applies them.
- Forwarding `metrics query` to the host through the request socket. The bind makes the in-sandbox query see the same
  files; forwarding is a separate decision.
- The live proof of `p-hytojcrndt` itself. It stays its own row; the live run here may serve both.

## Prior art (reused and missing)

- **Reused:** `head-cargo-target` (`resolver.rs`, spec §9.6): a session-only resource placed after the masks.
  `launch_program_bind_backs`: a read-only bind of a path inside a machine-private root, after its mask.
  `mailbox-record` (`workspace_paths.rs`): the only grant that opens a named part of `.fgos` writable, by name and not
  through `workspace-paths` (which refuses `.fgos`). `MachineRootsInput.login_stores`: the account inventory's login
  directories, already in the resolver input. `project_transcript_dirs` and `encode_project_dir`
  (`packages/observe/rust/src/sources/claude_transcripts.rs`): the one discovery of a project's and its worktrees'
  transcript directories; `fgos-execution-engine` already depends on `fgos-observe`. `private_detail.rs`
  `ignore_itself`: the self-ignoring private store directory. The `HeadGrant` booleans `mailbox` and `peers`
  (`session_attempt.rs`) and the persona cage (`permissions.rs` `head_cage`).
- **Missing:** a grant naming transcript directories; a writable drafts directory under the private store; a citation
  source reading more than one Claude config directory; the text curation procedure; the live curation case.
- **History checked:** `git log -S'project-transcripts'` and `-S'transcript-read'` on `origin/main` find nothing; the
  coach plan's Q1 is the first proposal of such a grant. Confinement hid `~/.fgos/private` on 2026-11-06 ("an attempt
  sees only its own login"), which is why the coach lacks these reads today; this plan keeps that rule for every login
  file and opens only `projects/<encoded project>*` directories.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Grant resource `project-transcripts` (read-only transcript binds, writable drafts directory, env `FGOS_TRANSCRIPT_CONFIG_DIRS`) | agent-confinement | survivor: `resolve_confinement_resources` in `packages/execution/engine/src/confinement/policy/resolver.rs`; same shape as `head-cargo-target` and `mailbox-record` |
| `transcripts` on the coach's persona row and on the cage | session-host/head-permissions.v1 | data row; `head_cage` carries it like `mailbox` and `peers` |
| `HeadGrant.transcripts` and its requirement | agent-confinement | survivor: `requirement_of` in `packages/execution/engine/src/transport_round/session_attempt.rs` |
| Public transcript discovery and the config-dirs env name | observe | survivor: `project_transcript_dirs` in `packages/observe/rust/src/sources/claude_transcripts.rs` |
| Private drafts directory | observe/observe.friction.v1 | survivor: `ignore_itself` in `packages/observe/rust/src/private_detail.rs` |
| Citation source over several config directories | observe | survivor: `TranscriptCitationSource` in `packages/observe/rust/src/sources/transcript_citations.rs` |
| Text curation procedure | observe | survivor: `core/skills/fgos-coach/references/curation.md` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Transcript grant in the confinement resolver](phase-01-confinement-grant.md) | - | packages/execution/engine/src/confinement/policy/resolver.rs, packages/execution/engine/src/confinement/policy/workspace_paths.rs, packages/execution/engine/tests/confinement_policy.rs, packages/execution/engine/tests/confinement_driver.rs, packages/execution/contracts/confinement-policy/policy.v1.json, packages/execution/contracts/confinement-policy/resources.v1.json, packages/observe/rust/src/sources/claude_transcripts.rs, packages/observe/rust/src/private_detail.rs, docs/platform/agent-confinement/spec.md | 1 | draft |
| 2 | [Coach persona carries the grant](phase-02-coach-persona-grant.md) | 1 | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/tests/permissions.rs, packages/execution/engine/src/transport_round/session_attempt.rs, packages/execution/contracts/transport-round/session-attempt.v1.json, packages/execution/engine/tests/transport_round.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/unit_run_host/session_attempt.rs, docs/platform/session-host/spec.md | 2 | draft |
| 3 | [Text curation: citations over every config dir and the procedure](phase-03-text-curation.md) | 1 | packages/observe/rust/src/sources/transcript_citations.rs, packages/observe/rust/tests/transcript_citations.rs, packages/observe/rust/tests/fixtures/transcript-citations/**, apps/fgos/src/wiring/observe_query.rs, core/skills/fgos-coach/SKILL.md, core/skills/fgos-coach/references/curation.md, core/agents/coach.yaml, docs/platform/observe/spec.md | 2 | draft |
| 4 | [Integrate: live curation case, changelog, surfaces, gate](phase-04-integrate.md) | 2, 3 | test/live/coach-run.live.mjs, changelog.d/261218-1003-coach-transcript-read-grant.md, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, plans/261218-1003-coach-transcript-read-grant/reports/** | 3 | draft |

Waves:

- **Wave 1:** phase 1 alone. It owns the resource name, the env name and the public discovery that phases 2 and 3
  use.
- **Wave 2:** phases 2 and 3 in parallel. Phase 2 is session host data, the engine's session attempt and the head
  start wiring; phase 3 is the citation source, the observe query wiring and the coach's text. No shared file.
- **Wave 3:** phase 4 on the plan branch: the live case, the changelog fragment, `npm run build:skills` (generated
  surfaces, never hand-merged) and the closing gate on the combined tree.

Hot files: `resolver.rs` (phase 1 only), `core/skills/fgos-coach/SKILL.md` (phase 3 only; phase 4 regenerates its
surfaces). Checked 2026-12-18: `fgos resource-check --plan` answers `accept (4 units, 0 findings)` with waves 1 / 2, 3
/ 4, and `fgos resource-check --portfolio --plan` reports no blocking finding for this plan.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| new grant kind `project-transcripts`: the coach persona reads this project's Claude transcript and memory directories read-only and writes `.fgos/observe/private/coach/` (a widened trust boundary) | q-njdhpfyb64 (filed against `plan:261122-2110-coach-agent-and-observe-views`, whose Q1 it is): answered A by owner in chat 2026-12-18 10:02. The question door refused the agent recording it (`answer-not-owner`); the secretary records A on q-njdhpfyb64 through the secretary route before `ready` |

### Split
Smallest parallel pieces by disjoint footprint (three waves); no staged release, because the grant is inert until
phase 2 puts it on the coach's row, and the curation text only runs inside a coach that has it. Reverse path: revert
the plan branch's merge commit; drafts already written stay under their own ignore file.

## Owner questions

None open. The one boundary item is answered (Beyond the rule, above). Everything else here is decided from the
evidence: the set of config directories (measured on this machine: this project's transcripts sit in `~/.claude` and
in four login stores under `~/.fgos/private/claude-*`), the drafts name, and the `config explain` row (a read the
coach needs to honour its own budget key).

## Risks and rollback

| Risk | Level | Proof point |
|---|---|---|
| A bind inside a masked login store also exposes the store's login files | high | Criterion 2's driver probe reads the credential file beside `projects/` and must fail |
| bwrap cannot create the mount point of a bind-back under the tmpfs mask | medium | Phase 1 follows `launch_program_bind_backs`, which binds inside a masked root today; criterion 2 runs it in a real sandbox |
| A new worktree's transcript directory appears after the coach started and is not bound | low | Accepted: a coach run is short, and the next run binds it; stated in the spec |
| Drafts land in git | medium | The drafts directory is created through the private store's self-ignoring door; criterion 1 checks the `.gitignore` |
| The coach copies private transcript text into its report or a question | medium | Criterion 7 greps the report for the fixture's private phrase; the procedure says paths and line numbers only |
| `metrics query` inside the sandbox reads the coach's private `CLAUDE_CONFIG_DIR`, not the bound stores | medium | `FGOS_TRANSCRIPT_CONFIG_DIRS` set by the resource; criterion 5 |
| The driver probe cannot run inside a confined seat (nested bwrap) | medium | It runs on the host in the closing gate's selection; the phase names the test |

Rollback: each phase is one commit on the plan branch, landed through `fgos land`. Reverting phase 2 removes the grant
from the coach's row, so no head gets the binds and the resolver code is inert. The single revert path for the whole
plan is to revert its phase commits in reverse wave order.
