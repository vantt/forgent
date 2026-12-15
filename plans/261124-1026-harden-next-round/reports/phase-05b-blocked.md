# Phase 5b: what is done and what waits on the owner (2026-12-15)

## Done on the branch

- Deleted (D-R12): REST `POST /v1/work/{id}/take|return|reject`, `POST /v1/runner/tick`; MCP `take_work`,
  `return_work`, `reject_work`, `ask_work`, `answer_work` (never rebound to `questions`; a test proves no bound
  function answers a question or drives the runner). The web client drops `takeWork`, `returnWork`, `rejectWork`,
  `runnerTick`; no screen used them.
- Rebound (D-R12): `GET /v1/ready` → `fgos backlog query ready`, `GET /v1/rollup/{id}` → `fgos backlog query goal <id>`,
  `GET /v1/graph` → `fgos backlog query order`, and the MCP `ready_work()`, `rollup(id)`, `graph()`. No screen of the
  web client or the herdr dashboard read these three, so the shape change breaks no consumer.
- `approve_work` and `POST /v1/work/{id}/approve` stay for 5f; REST `POST /v1/work/{id}/answer` stays until 5h.

## Blocked: the Work cockpits have no native list view (decision question)

**Decided A (owner, 2026-12-15, chat).** Retire the Work panels and screens; keep the question screens. Carried out on
the branch the same day; see the 5b phase file's Close section.

**What is happening.** D-R12 says to rebind `list`, `show` and `triage` to `backlog show|query`. Three consumers
cannot be rebound that way:

- the gateway's `GET /v1/work` (and MCP `list_work`), `GET /v1/state/digest` (its hash is the `list` envelope's),
  `GET /v1/work/{id}` and `/docs` (the web Taskboard and TaskDetail screens render the Work list map, the
  `WorkDetail` logs — ask history, decisions, gates, settlement — and the `docsRef` narrative);
- the herdr dashboard's five panels (`packages/herdr-fgos-common/rust/src/fgos.rs` `fetch_triage`, `fetch_doing`,
  `fetch_need_answer`, `fetch_after_deliver` over `fgos triage` / `fgos list --all`, and `fetch_merge_list` over
  `fgos merge list`), plus its pick, Discover and auto-merge launchers, which start sessions that run `fgos take`,
  `fgos discover` and `fgos approve`.

**Cause.** The work-item door has no view that lists rows with their facts: `backlog query` answers ids only
(`ready`, `order`, `goal`, ...), `goals` answers goal rows only, and `backlog show` answers one row. Measured on this
machine: `fgos backlog query order` 0.45 s and `fgos backlog show <id>` 0.20 s per row, with about 300 open rows, so a
per-row fan-out costs about a minute per dashboard refresh. `WorkDetail`'s logs and `docsRef` have no item-record
counterpart at all. Both dashboards are cockpits of the Work lifecycle that decision 78 deletes.

**Options.**

- **(a) Retire the Work panels; keep the question surfaces.** Delete the web Taskboard and TaskDetail screens with
  `GET /v1/work`, `/work/{id}`, `/docs`, `/state/digest` and MCP `list_work`/`get_work`; reduce the herdr dashboard to
  its NEED ANSWER panel rebound to `fgos questions list --json` (pick, Discover, auto-merge and the merge list go).
  About 1 session, Rust and TS shrink. Users of other projects lose the item board until a native one exists.
- (b) Add one read view to the work-item door (`fgos backlog query rows`: id, title, status, stage, priority,
  dependsOn of every open row) and rebuild both boards on it, the detail screen on `backlog show`. About 2–3 sessions;
  a new view is a feature (RUL104), so it needs the owner's pick.
- (c) Leave both cockpits on the Work verbs until 5g–5i delete them; then they break in place. 0 sessions now, a
  broken surface later (against L10).

**Recommendation.** (a): it is the only option that is "better, not bigger" and leaves no surface calling a deleted
verb; the board can come back on the item record as (b) when someone asks for it. Owner-dependent because other
projects use these dashboards (mission #1) and the gateway discussion `ds-64l3h22msc` is still open.

**Scope of the answer.** The rest of phase 5b only (`apps/fgos-gateway/`, `herdr-dashboard/`,
`packages/herdr-fgos-common/rust/src/fgos.rs`); 5d–5i wait on it only where they delete `list`, `show`, `triage`,
`merge`, `take`, `discover` and `approve`. Default if no answer before 5g starts: (a).
