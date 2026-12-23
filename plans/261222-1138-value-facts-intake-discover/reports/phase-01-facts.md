# Phase 1: facts and footprint measurement

Date: 2026-12-22. Source rechecked: `2191f9a032fb4dedd4699c18fbb8cd595c2e9bfe` in the phase-1 linked worktree. This report answers steps 1–6 of `phase-01-facts-and-measure.md`; it changes no implementation, permissions, skills or plan decisions.

**Finding:** the footprint results support D2's research duty and the vocabulary mapping in D4, but automatic discovery launch is absent even for an existing case: the shipped activity names no capability, so the keeper raises `needs-missing` and starts nothing. Today a discover run starts only when a session dispatches it. D9 is not implementable by the phase-5 permission-table edit alone. A confined worker's `fgos choose` fails today on the read-only Event Store. That worker is not governed by `head-permissions.v1.json`. Exploring runs in a shaper head, inline in a planner head on re-entry, or inline from `fgos-coding-shaping` in its current session, possibly an ordinary session with no head persona. Session-dispatched discovery executes in an implementer worker, including when a lead dispatches it. Granting the lead permission does not grant its worker permission, granting only the shaper leaves the planner's exploring call at `ask`, and head-table grants do not govern an ordinary session's local calls.

## Input and evidence limits

The assigned `reports/phase-01-measurement-raw.md` is absent from this linked worktree. Its supplied copy was read, unchanged, at `/home/vantt/projects/forgent/plans/261222-1138-value-facts-intake-discover/reports/phase-01-measurement-raw.md` (SHA-256 `3d59d74c08a73cde2e797bc6b78660838642ff3d2387a8359e58793864b88b86`). No copy was created here. The five research timings, token counts, verdicts and original open-row selection below are attributed to that input; they were not remeasured by launching five more researchers. Repository files, vocabulary and permission anchors were checked against this worktree, and the risk commands and worker refusal were rechecked live through the installed `fgos`. Plain `fgos` runs the activated release, so live results and checked-out source inspection are identified separately.

The input's permission and discovery-skill line numbers have drifted. The anchors below replace them. The input's proposed lead/shaper permission edit is corrected below rather than adopted as a worker grant.

## 1. Permissions and actual execution paths (D9)

### Head-table answers versus a worker's rights

The table is a head-session contract, not a worker-role registry: `packages/session-host/contracts/head-permissions.v1.json:3`. There is no `implementer` persona in it. Inheritance and longest-prefix/strictest-tie rules are at `:9`, implemented by `packages/session-host/rust/src/permissions.rs:440–474`; no matching row gives `ask` unless the missing verb is a registered read, which gives `deny`.

These are **source-table answers**, obtained by reading the persona rules, not claims of executing writes from live heads:

| Caller | `choose` | `choose settle` | `backlog set` | `gate risk` |
|---|---|---|---|---|
| Confined unit-run worker, including role `implementer` | No head-table decision; local | No head-table decision; local | No head-table decision; local | No head-table decision; local read |
| Ordinary session with no head persona (`fgos-coding-shaping` handoff to exploring) | No head-table decision; local rights | No head-table decision; local rights | No head-table decision; local rights | No head-table decision; local read |
| Secretary head | allow | allow | allow, inherited | ask if submitted to the table; actual CLI runs locally |
| Shaper head (normal exploring) | ask | ask | allow, inherited | ask if submitted to the table; actual CLI runs locally |
| Lead head (conductor of deliver) | ask | ask | allow, inherited | ask if submitted to the table; actual CLI runs locally |
| Planner head (exploring re-entry during planning) | ask | ask | allow, inherited | ask if submitted to the table; actual CLI runs locally |

Current anchors in `packages/session-host/contracts/head-permissions.v1.json`:

- `head.rules` begins at `:17`; inherited `backlog set` is **`:34`**, not the input's `:32`.
- `lead` begins at **`:47`**, inherits `head` at `:48`, and has rules at `:52–68`; neither choice grant is present.
- `planner` begins at `:70`, inherits `head` at `:71`, with rules at `:75–79`.
- `shaper` begins at **`:81`**, inherits `head` at `:82`, with rules at `:86–92`; neither choice grant is present.
- `supervisor` begins at **`:111`**, inherits `head` at `:112`.
- `secretary` begins at **`:149`**, inherits `supervisor` at `:150`; the explicit grants remain `choose` at **`:156`** and `choose settle` at **`:157`**.
- No persona has a `gate risk` row. The shared `head` is not an appropriate place for a scoped D9 grant. The phase-5 phrase “still deny for an unrelated persona” is inaccurate for ungranted choice calls: the current answer is **ask**, not deny.

Live `fgos can-i --json choose`, `fgos can-i --json choose settle`, `fgos can-i --json backlog set`, and `fgos can-i --json gate risk` each exited 0 here with this `data` payload:

```json
{"decision":null,"persona":null,"reason":"no head persona applies outside a head: the call runs locally under the caller's own rights"}
```

That is not an `allow`. Current implementation: `apps/fgos/src/wiring/can_i.rs:72–74` reads a known `FGOS_HEAD_PERSONA`; `:87–100` returns the table simulation for a named persona or the null answer outside a head. The input's `:88–92` null-answer anchor is obsolete.

### Why a head grant does not reach a confined worker

`apps/fgos/src/main.rs:437–442` asks `confined_head_call` whether to forward. A head request socket comes from `FGOS_HEAD_REQUEST_SOCKET` (`apps/fgos/src/wiring/supervision.rs:6732`, `:7039–7042`). `packages/run-supervisor/contracts/envelope.v3.json:46` reserves `session` and its request socket for head-session attempts.

Without a head socket, `apps/fgos/src/routing.rs:835–839` uses `worker_door` at `:738–754`. Its enumerated verbs do not include `choose`, `choose settle`, `backlog set` or `gate risk`. Those calls therefore continue locally, under the worker's filesystem confinement. A parent's `lead` persona is not inherited as a worker head grant.

There is a second distinction in the raw input: even for a head, a verb with no registered table row is not automatically forwarded. `packages/session-host/rust/src/permissions.rs:505–510` returns no route, and `apps/fgos/src/routing.rs:800–815` consequently returns to local execution. Today `gate risk` has no row anywhere. Its hypothetical `can-i` answer is `ask`, but its actual CLI execution is a local read. Its implementation returns `risk_of(...)` before the write/caller path (`apps/fgos/src/wiring/human_gate.rs:598–610`). No `gate risk` grant change is needed to explain the successful worker measurements.

### Reproduced worker refusal; help is not write proof

Live command in this confined producer:

```text
fgos choose --job value-facts-phase-01-probe --text 'Read-only worker event-store probe' --kind row-risk --json
```

Exit **2**, with this exact output (including the shim's project notice):

```text
fgos: using project /home/vantt/projects/forgent
fgos: event-store-io: io-error: open /home/vantt/projects/forgent/.git/fgos/events/locks/event-append.lock: Read-only file system (os error 30)
```

This independently reproduces the input's probe `unit-run-1797920955375-83a04d49`. No successful choice answer or fact write is claimed. The refusal was recorded, not bypassed.

The reason is structural, not merely a missing model: `apps/fgos/src/wiring/choose.rs:195–196` opens the Event Store decision log; `packages/choice/rust/src/choose.rs:121` records an answer even for no-decision outcomes. Settlement opens the same log and calls `settled` (`apps/fgos/src/wiring/choose.rs:283–285`); its adapter appends a settlement at `packages/choice/event-log/src/lib.rs:109–114`. A value update builds `FactsSet` in `apps/fgos/src/wiring/backlog_door.rs:631–659` and uses `append_all` at `:686`. These writes do not become available merely because a worker can start their local parser.

`fgos choose settle --help` and `fgos backlog set --help` also succeeded here, exit 0. Help is intercepted before confinement routing/operations (`apps/fgos/src/main.rs:424–428`); it proves help availability only. No real settlement or backlog write was attempted as proof of access.

### Who starts discovery and exploring today

| Path | Launcher/conductor | Process that executes the stage |
|---|---|---|
| `coding/discover` | A session opens the case through the workflow door and dispatches its activity through `fgos run`. The shipped `judge-ambiguity` activity names no capability; even for an existing eligible case, the keeper raises `needs-missing` and starts nothing. | Session-dispatched implementer worker executing `discovery/judge-ambiguity`, with `fgos-coding-discovering`; not a head persona. |
| Discovery while delivering a plan | Lead head conducts `coding/deliver` and dispatches `judge-ambiguity` as an activity. | The dispatched implementer worker; the conductor's head permissions do not travel with it. |
| Normal `coding/shape` / exploring | Keeper resolves the workflow's role need and starts `fgos session start shaper ...`. | Shaper head, doing its reasoning inline. |
| Exploring re-entry from `coding/plan` | Keeper starts the planner head for `coding/plan`; `fgos-coding-planning` then invokes `fgos-coding-exploring` directly in that same session when it finds a material CONTEXT.md gap. | Planner head, retaining its planner permissions; no new shaper session or worker is launched for this call, and the item stays in planning. |
| Terminal item handoff from `fgos-coding-shaping` | After the discussion converges, the skill invokes `fgos-coding-exploring`, then planning, in its own current session. It does not start a head or worker for exploring; that session may be an ordinary session with no head persona. | Retains the caller's rights: shaper-head rules if it is a shaper head; otherwise its actual head persona's rules, or local filesystem/OS rights with no head-table decision outside a head. The skill name grants no persona or write access. |

Evidence: `domains/coding/workflows/discover.yaml:13`, `:21–25`, `:38` declares case/solo/implementer; `domains/coding/task-specs/judge-ambiguity.md:3` agrees. At `discover.yaml:38`, `unit` contains only `pattern: solo`; neither it nor the steps at `:15–30` supplies a capability or a unit template carrying one. `packages/workflow/rust/src/records.rs:75–110` reads only `unit.capability` or matching step-unit template capabilities and emits `needs` only when exactly one distinct capability exists. The shipped activity therefore has no `needs`; its operation, role and skill do not substitute for a capability. For an eligible record with no wait or hold, `packages/supervision/rust/src/keeper.rs:254–257`, `:281–284` raises a `needs-judgement` event with reason **`needs-missing`**, not a start. The generic capability-start code at `apps/fgos/src/wiring/supervision.rs:4075–4088`, `:4224–4238`, `:4259–4261` is not reached for this activity.

`domains/coding/workflows/deliver.yaml:14`, `:22–25` distinguishes the lead runner from the implementer discovery operation. `domains/coding/workflows/shape.yaml:10`, `:13–22` declares shaper and exploring; the operation's `role: implementer` is not a new head persona. `domains/coding/skills/fgos-coding-exploring/SKILL.md:32–33` says to reason in that session. Keeper starts role heads through `apps/fgos/src/wiring/supervision.rs:4246–4257` and `HostStart` at `:1566–1577`.

The planner runner is explicit at `domains/coding/workflows/plan.yaml:11`; its planning skill is at `:17`. The same-session call is required by `domains/coding/skills/fgos-coding-planning/SKILL.md:129–135` and recognized by the exploring skill at `domains/coding/skills/fgos-coding-exploring/SKILL.md:17–21`. Its re-entry reference (`domains/coding/skills/fgos-coding-exploring/references/re-entry-from-planning.md:13–34`) limits the work to the recorded gap, skips the repeated context gate and returns to planning; it provides no different persona or choice grant. The additional shaping caller is explicit at `domains/coding/skills/fgos-coding-shaping/SKILL.md:93–97`, `:115–116`: invoke exploring in this same session. Its worktree rule at `:34–36` accommodates a session where no head start made the worktree. Outside a head, `apps/fgos/src/wiring/can_i.rs:72–74`, `:97–100` gives no head-table decision and uses the caller's local rights; this is not an `allow` or proof of a successful write. These are inspected launch paths, not newly launched discovery/exploring runs in this measurement.

**Current launch gaps and D2 / acceptance criterion 10:** automatic discovery is absent at both boundaries. `packages/workflow/rust/src/records.rs:276–281` emits `hold: case-runner:<workflow>` for a next workflow whose runner is a case; its comment explicitly says no door opens a case for an item. Opening a case does not solve launch either: the shipped discovery activity has no capability, so the keeper raises `needs-missing` and starts nothing, as traced above. Role runners produce keeper needs at `:283–292`. Today a discover run starts only when a session dispatches it. D2's “always runs” remains an intended requirement, not shipped automatic scheduling; changing the discovery skill's research/write duties alone cannot ensure every row reaches discovery. Acceptance criterion 10 (`plan.md:84`) must name a session to dispatch the first real discover run after activation and obtain evidence-bearing effort/risk writes from that run. Such a live proof would establish the dispatched run's behavior, not D2's universal launch guarantee. If D2 requires automatic launch for every row, both launch gaps still need a supported resolution; this report changes no workflow or plan decision. Exploring's planning re-entry and shaping handoff both retain their actual caller's execution rights.

### Consequence for D9 and phase 5

Keep the owner-approved intent of D9 (`q-oiodg6j3qv`): give the actual discover/exploring executors access to `choose` and `choose settle`, with no unrelated grants. **Stop and resolve the execution contract before claiming phase 5 ready or complete.** There is no worker persona block to edit in `head-permissions.v1.json`. The relevant head blocks are **`personas.shaper.rules` (`:86–92`) for workflow-launched exploring and `personas.planner.rules` (`:75–79`) for exploring re-entry**. The `fgos-coding-shaping` handoff uses whichever session already runs it; an ordinary session has no persona block to grant and uses local rights. Adding grants to `personas.lead.rules` alone would only affect the conductor and would not fix the discovery worker. The raw input's proposed shaper/lead pair is therefore not a complete D9 implementation.

Phase 5 must cover workflow-launched exploring, the planner's inline call and the shaping skill's same-session handoff: both `choose` and `choose settle` currently answer `ask` for the planner, while `backlog set` is inherited `allow`. Under D3's refresh-at-the-end rule, there is no approved exception that skips the refresh merely because exploring was called from planning or shaping. Carry that duty and its choice access into each path; a shaper-only grant would leave D3 incomplete. For an ordinary shaping session, verify its local decision-log and fact-write access rather than inventing a persona grant. Keep head grants scoped to actual exploring callers rather than the shared `head` block.

Phase 5 needs a named, supported execution path that can record the decision, settle a different final pick, and write effort/risk from the real discovery boundary. The existing worker lacks that write path today; the already-approved choice intent does not itself grant writable Event Store mounts or grant additional verbs. Resolve this with the lead/supervisor within the plan's authority, and seek an owner direction only if the solution exceeds D9's approved scope. This report does not choose or implement a new proxy, widen the cage, add a worker persona, or delegate the final judgment to the secretary.

Required proof must exercise a real session-dispatched confined discovery worker and **all three exploring invocation paths (workflow shaper, planner re-entry and shaping handoff, including an ordinary session with no head persona)**: a logged choice, a settlement for a different pick, and an evidence-bearing fact write on clear; no effort/risk write on unclear. Verify that planner re-entry retains its session and planning stage while performing D3's refresh, and that the shaping handoff retains its actual caller's rights. A `can-i` result from a lead, a persona simulation, or `--help` is insufficient. The planner is an affected exploring caller, not the unrelated persona for the negative permission check; preserve a genuinely unrelated persona's existing `ask` outcome unless another decision explicitly changes it. Phase 5's shared evaluation must also retain the actual project risk configuration, as section 3 shows.

## 2. Vocabulary and final D4 mapping

| Vocabulary | Current values | Checked source |
|---|---|---|
| Discovery `classification.kind` | `bug`, `chore`, `design`, `docs`, `feature`, `task` | `domains/coding/registry.yaml:93–99` |
| Discovery `classification.risk` | `light`, `standard`, `heavy` | `domains/coding/registry.yaml:100–103` |
| Discovery `size` | `light`, `standard`, `heavy` | `domains/coding/skills/fgos-coding-discovering/SKILL.md:122` |
| Discovery `rigor` | `low`, `standard`, `high`, `critical` | Same skill, `:123` |
| Value-fact `effort` | `S`, `M`, `L` | `packages/work-item/rust/src/model/value.rs:15` |
| Value-fact `risk` | `low`, `medium`, `high` | Same file, `:17` |
| Value-fact `mission`; `tier`; `source` | `project/workflow/self`; `ship-faster/release-humans/dod/polish`; `set/decide` | Same file, `:11`, `:13`, `:19` |

The input's discovery-skill `:127–130` vocabulary anchor is wrong for this tree: those lines record the verdict. The vocabulary is at `:120–124`. Discovery's existing classification `risk` is **not** the value-fact `risk`, nor is it the input to the rigor mapping. Do not write `light/standard/heavy` through `backlog set --risk`.

| Discovery input | Value fact | Final mapping |
|---|---|---|
| `size: light` | effort | `S` |
| `size: standard` | effort | `M` |
| `size: heavy` | effort | `L` |
| `rigor: low` | risk | `low` |
| `rigor: standard` | risk | `medium` |
| `rigor: high` | risk | `high` |
| `rigor: critical` | risk | `high` |

Every declared input value is covered; critical joins high. Use `fgos gate risk` over the footprint as mechanical evidence and retain a mechanical `high` as a high-risk floor. A mechanical `low` is not permission to lower a higher judgment: paths omit semantic consequences, as the mailbox example shows. This is a shared-evaluation rule to carry into phase 4, not existing automatic mapping code. The skill currently asks for classification only on clear (`:115–124`) and forbids unsupported judgment (`:151–155`, `:161–162`). An unclear verdict writes no effort or risk under D2/D4.

## 3. Five-row measurement, footprint usability and mechanical risk

The input reports five open rows with bodies in different areas. Its elapsed times and rough tokens cover each whole research worker run (including context and tool turns), not isolated model inference, incremental footprint-only cost or a currency price. The verdict on the seat-binding row is unclear; a usable footprint is not a clear product verdict.

| Row / area / research verdict | Elapsed / turns | Uncached input | Cache-read | Output | Non-cached input + output | Returned files |
|---|---:|---:|---:|---:|---:|---:|
| `p-32aibvgmma` / git / clear | 93 s / 17 | 116,832 | 1,240,989 | 13,344 | 130,176 | 3 |
| `p-ha5c5pogm6` / mailbox / clear | 136 s / 22 | 273,394 | 3,402,972 | 22,297 | 295,691 | 20 |
| `p-fatpnnyg6h` / scheduler / clear | 47 s / 11 | 88,133 | 615,947 | 6,344 | 94,477 | 5 |
| `p-v2x355vbgr` / seat-binding / unclear | 211 s / 32 | 271,631 | 5,155,107 | 32,259 | 303,890 | 14 |
| `p-stne6udwdg` / documentation / clear | 39 s / 9 | 59,300 | 333,673 | 4,723 | 64,023 | 1 |

Total elapsed across the five runs: **526 s**; mean **105.2 s**, median **93 s**, range **39–211 s**. Total uncached input **809,290**, output **78,967**, cache-read **10,748,688**; mean non-cached input plus output **177,651.4 tokens**. These are a small-sample cost observation, not a latency guarantee or evidence that every clear request requires a full worker of the same size.

### Risk results reproduced with the source project's configuration

Each footprint's `file:line` entries was converted to a JSON array of bare file paths (strip line anchors; omit no file) and supplied on stdin to:

```text
fgos gate risk --dir /home/vantt/projects/forgent --paths - --json
```

All five commands exited 0. Current outputs reproduce the raw input:

| Row | `riskClass` | `matched` | Researcher's expected class / interpretation |
|---|---|---|---|
| git | high | `cores`: `packages/event-store/rust/src/refspec.rs`, `packages/event-store/rust/tests/offline_sync.rs` | high; Event Store/Git ref handling |
| mailbox | low | `[]` | medium is a reasonable human judgment for OS-lock/trust changes; mechanical coverage misses this semantic risk |
| scheduler | low | `[]` | low; localized pulse/clock behavior |
| seat-binding | high | `iron-law`: `packages/execution/rust/src/decide.rs`, `packages/execution/rust/src/bind.rs`, `packages/execution/rust/src/executor_model.rs` | high; execution selection/binding, while the request remains unclear |
| documentation | low | `[]` | low; documentation change |

The expected classes are a reasoned comparison, **not** independent owner labels or measured accuracy. In particular, four plausible agreements out of five do not establish a calibrated risk classifier.

Sources: `docs/platform/human-gate/spec.md:149–168` defines path risk and the repository-specific classes. Bundled generic classes are `core/config-standard/riskPaths.yaml:8–24`. The active source-project file is `/home/vantt/projects/forgent/.fgos/config.yaml:535–592`: `iron-law` at `:539–554`, `cores` at `:556–565`, `contracts` at `:576–583`, and `config-schema` at `:585–592`. Mailbox is not a matching high-class path in these lists. The output key is **`riskClass`**, not the human-readable `risk: high` display.

### Usability and worktree caveat

Rechecking the returned paths found **43/43 (100%) regular files in the source project**, with no prose entries. In this linked worktree, **42/43 (97.7%)** exist: `.fgos/config.yaml` from the seat-binding footprint is absent here. All supplied numeric line anchors fit within the corresponding existing worktree file, and the config anchors fit its source-project file. This is syntactic/path usability, not proof that all future edits are listed or that the research's proposed changes are correct. The source-project footprint arrays are usable directly by the gate **after extraction of bare paths**; the markdown `file:line` citations are not the JSON path array itself.

A live replay from this worktree without `--dir` returned **low / `matched: []` for all five lists**, exit 0, including the two known-high footprints. The shim still printed `fgos: using project /home/vantt/projects/forgent`; that notice alone did not establish that the gate read the project risk classes. Explicit `--dir /home/vantt/projects/forgent` restored the high results above. Do not treat an unconfigured worktree's empty matches as verified low risk. Phase 4/5 must name the actual project/configuration for the shared evaluation and verify a known high path there; this report changes no configuration.

## 4. D5: the model prior still needs phase 3

The four kinds are declared at `core/choice/kinds.yaml:20`, `:27`, `:35`, `:41`; the comment at `:18–19` explicitly says callers currently supply their options. `packages/choice/rust/src/kinds.rs:139–149` only builds options for `domain` and `intent`. The current sweep owns the row-option builders in `apps/fgos/src/wiring/value_classify.rs:52–123`; the CLI builds kind-only questions in `apps/fgos/src/wiring/choose.rs:264–270`. Missing options yield `no-decision/malformed` at `packages/choice/rust/src/choose.rs:47–54`, followed by the required log append at `:121`.

Thus a permission fix alone does not make a direct `choose --kind row-effort` prior useful. Phase 3 must move the option builders before phases 4/5 rely on D5, and the actual executor must be able to append the choice and the skill's settlement. Keep the model as a prior and the skill judgment as final; a model failure never proves that the Event Store is writable. This run's EROFS refusal does not certify that a model was called or returned an answer.

## 5. Recommendations and verification

- **D2 — keep the research duty; resolve launch before claiming “always runs”:** one standing footprint question produces inspectable evidence even without another ambiguity (43 source-project files across five areas); let discover scale research to need. Budget from the reported 39–211 s whole-worker range and preserve unclear/no-fact behavior. Today only a session dispatch starts discover: the bare-row seam holds and the shipped existing-case activity raises `needs-missing`. Name the dispatching session for acceptance criterion 10's first real run; its fact-write evidence will not prove automatic launch for every row. Neither launch nor the worker write path is already solved.
- **D4 — keep, with explicit operational corrections:** retain the complete size/rigor mapping above, separate the two risk vocabularies, use the actual project risk classes, and preserve semantic judgment above the mechanical floor. Mailbox shows why path matches cannot be the final risk judgment.
- **D5 — keep, pending its implementation dependency:** phase 3 supplies row options; phase 5 needs an executable decision-log/settlement path before the model prior is usable from a confined worker.
- **D9 / phase 5 — stop and resolve the execution path:** the approved worker choice grant cannot be achieved solely by adding head-table rows. Cover workflow shaper, planner re-entry and shaping's same-session exploring calls (including an ordinary session with local rights), retain D3's refresh on each path, identify the actual writer for each verb, and prove it from the real worker/head/ordinary-session boundaries before claiming completion. No grants were changed in phase 1.

The initial literal phase check, `fgos coding plan check plans/261222-1138-value-facts-intake-discover`, exited 1 in this worktree. Exact output:

```text
fgos: using project /home/vantt/projects/forgent
fgos: error: no project here: no .fgos directory above "/home/vantt/projects/forgent-worktrees/261222-1138-value-facts-intake-discover-p01" (the home directory's .fgos is the machine's global directory, never a project store) -- run the command inside a project, pass --dir <project root>, or run 'fgctl init' in the project
```

With the project named explicitly, the check of this worktree's plan succeeds:

```text
fgos coding plan check /home/vantt/projects/forgent-worktrees/261222-1138-value-facts-intake-discover-p01/plans/261222-1138-value-facts-intake-discover --dir /home/vantt/projects/forgent
ok 261222-1138-value-facts-intake-discover
```

Verification is a plan-shape check plus the source/risk/refusal checks described above, not a full release gate or successful worker-write test. Only this report is updated in the worktree; the required result claim is outside it. No source file, input measurement, permission table or other plan file was changed; no staging, commits or lifecycle verbs were used.

## Appendix: returned footprint lists

These retain the input's `file:line` citations so each row's returned list and gate input are reviewable. Line extents were rechecked; the `.fgos/config.yaml` entry belongs to the source project, as noted above. Each citation yields one gate path by removing the colon and line suffix.

### p-32aibvgmma

- `apps/fgos/src/wiring/doctor/git.rs:717-783,252-268,1175-1241`
- `packages/event-store/rust/src/refspec.rs:21-24,36-39`
- `packages/event-store/rust/tests/offline_sync.rs:10-37`

### p-ha5c5pogm6

- `apps/fgos/src/wiring/mod.rs:38-63`
- `apps/fgos/src/wiring/mailbox_verbs_unsupported.rs:42-57`
- `apps/fgos/src/wiring/mailbox_sync_unsupported.rs:1-8`
- `apps/fgos/src/wiring/mailbox_verbs.rs:477-482,715-720`
- `apps/fgos/src/wiring/mailbox_identity.rs:46-50,865-907,1010-1030,1309-1345`
- `apps/fgos/src/wiring/mailbox_body.rs:820,950`
- `apps/fgos/src/wiring/mailbox_ingest.rs:551`
- `apps/fgos/src/wiring/mailbox_remote.rs:813`
- `packages/mailbox/rust/store/Cargo.toml:27-28`
- `packages/mailbox/rust/store/src/lib.rs:19-28`
- `packages/mailbox/rust/store/src/record/mod.rs:45,434-446,700-733,768-780`
- `packages/mailbox/rust/store/src/record/bodies.rs:17,119-139`
- `packages/mailbox/rust/store/src/record/sys.rs:1-117`
- `packages/mailbox/rust/store/src/adapters/mod.rs:8-15`
- `packages/mailbox/rust/store/src/hook/mod.rs:4-19`
- `packages/mailbox/rust/store/src/hook/drain.rs:416,430,471,480,502,507,533,549`
- `test/cli/helpers/windows-gaps.mjs:12,57-61`
- `test/setup/doctor-registry.test.mjs:455-492`
- `test/cli/exit-code-table.test.mjs:23-28`
- `packages/mailbox/rust/store/tests/verbs.rs:2`

### p-fatpnnyg6h

- `packages/scheduler/rust/src/pulse.rs:45,90-94,115-117`
- `packages/scheduler/rust/tests/pulse.rs:120-129,200-222`
- `docs/platform/scheduler/spec.md:66-68,118-120`
- `packages/scheduler/rust/src/ports.rs:67-71`
- `apps/fgos/tests/scheduler_verbs.rs:215-219`

### p-v2x355vbgr

- `packages/execution/rust/src/decide.rs:64-111,193-238,437-527,647-766`
- `packages/execution/rust/src/bind.rs:1000-1246,1219-1236`
- `apps/fgos/src/wiring/head_session/start.rs:257-300,503-517,600,664-667,999-1020,1256`
- `apps/fgos/src/wiring/head_session/rotate.rs:1059-1076`
- `apps/fgos/src/wiring/head_session/vectors.rs:121-124`
- `apps/fgos/src/wiring/unit_run_host/accounts.rs:73-84,101-135`
- `apps/fgos/src/wiring/dispatch_decide.rs:451-514,595-617`
- `apps/fgos/src/wiring/unit_run_host/session_attempt.rs:365-394,480-496`
- `packages/execution/rust/src/executor_model.rs:290-326,1015-1039,1105-1140`
- `core/config-standard/runner.yaml:213-264,407-416`
- `.fgos/config.yaml:36-41,139-143`
- `packages/execution/rust/tests/golden_decide.rs:1-100`
- `packages/execution/rust/tests/golden_bind.rs:1-100`
- `apps/fgos/tests/head_session.rs:1-120`

### p-stne6udwdg

- `docs/how-to/measure-a-real-case.md:100-133,114-115,123-127,128-131`
