# Phase 3 (and wave-1 land): what ran, review dispositions

Lead: head:lead-forgent-261130-0940-any-ag-a3fb6. Date 2026-11-30.

## Wave 1 land

| phase | landed | note |
|---|---|---|
| 1 | `366dbcc63f` | fmt-only unit `ccf448a341` first; the first land attempt (ticket `c-5726-1796037890358`) failed on main's own red gate (`e8774950a9`, D-local ids in three backlog rows, event `33618196a0cf435a`); the supervisor fixed main in `76466eb5d5` |
| 2 | `62b56e2850` | the land conflicted with plan 261129-0719 in `packages/supervision/rust/tests/discussion_source.rs` (`land-conflict-aborted`). `fgos run --sync main` through the head socket drops `--sync` from the forwarded argv (both units' `syncBase` empty), so the phase was re-applied onto main in a fresh worktree `-p02r` by one unit: identical changed-line counts per file to the reviewed p02, one conflict resolved by keeping 0719's tests byte for byte and appending phase 2's |

Superseded and left for cleanup: worktree `/home/vantt/projects/forgent-worktrees/261130-0940-any-agent-row-and-planner-claim-p02` and branch `any-agent-row-and-planner-claim/p02` (its change is on main through `p02r`).

## Phase 3: landed `a27305685b`

Commits: `9a56496884` (door), `bca156ea59`, `a870a8ff18`, `b6148270ab` (three review rounds). Units ran on `claude` (sonnet) as a soft preference over decide's `gemini`, whose quota fell back to a flash model on every unit today; reason: stronger model for a door that adds a grant every head inherits.

Footprint widened for criterion 4: `packages/run-supervisor/rust/src/head_request.rs` (`28083c84d6`), `packages/session-host/rust/src/forwarder.rs` and `packages/session-host/rust/tests/forwarder.rs`.

Deviations from the phase file, forced by the code and accepted:

- The grant row is a forward row, not `policy: node`: `forwarder::plan` refuses an allow on a node row as an argv, and a node verb needs its own request frame and route.
- `--input -` from a confined head works because the client inside the cage reads the input and sends the bytes in the request body; `forward_exec` pipes them to the host child. The phase file's premise (the forwarded argv already gets the body on stdin) described `route_request`, not `forward_exec`.

Review dispositions (independent reviewer, three rounds, each accepted finding rechecked):

| finding | disposition |
|---|---|
| Path-valued `--input` crosses the cage; host opens any path (confused deputy) | accepted, fixed: client-side read, forwarder refuses a forwarded `backlog add` whose `--input` is not `-` |
| Criterion 4 proof was a script stub | accepted, fixed: stdin proof in `head_request.rs`, real-binary shaper proof in `backlog_add.rs`, bound-session proofs on both sides |
| Persona taken from `FGOS_HEAD_PERSONA` (P0 and `createdBy` spoofable) | accepted, fixed: persona only from held head roles |
| Persona-from-roles locked out bound heads | accepted, fixed: forwarded `backlog` runs as the role holder's bound session, the same holder resolution mail uses |
| Host-side env refusal refused unconfined heads' own files | accepted, fixed: moved to the forwarder |
| Untracked leftover row read as open | accepted, fixed: tracked rows only, through the Git door; a listing failure answers `dup-check-skipped` |
| Size cap checked on a stand-in render; unreadable metadata counted as 0 | accepted, fixed |
| Frame cap reached before the stdin cap (`bad-frame`) | accepted, fixed: client refuses `text-over-cap` on the encoded frame |
| Duplicated rule profile constant | accepted, fixed: one `PROFILE` in `fgos_agent_context_engine::store` |
| `stdin` accepted for every forwarded verb | rejected: general on purpose, no verb-name case in the window |
| "Run as role holder" as a permission-row property instead of verb names (`mailbox`, `backlog`) | deferred: polish across mail and backlog, outside this phase |
| `process_caller` in questions.rs rebuilt instead of shared | deferred: outside footprint |
| A section containing a `# Done when` line; direct test of `resolve_caller`; commit subject role spelling | deferred: polish |

Checks the last unit reported (run in its sandbox): fmt clean; `cargo test -p fgos --no-run` compiles every target; `backlog_add` 16, `portfolio_check` 15, `migrate_portfolio` 18, `session_write_publish` 5, `context_engine` 5; agent-context-engine store; session-host `permissions` and `forwarder`; run-supervisor `head_request` 78; `fgos --bin fgos routing` 37; `command-routes.test.mjs` 20. The land gate passed with `test/rust-host/command-routes.test.mjs`. The full gate runs in phase 5.

Impact analysis: GitNexus present but 32 commits behind; `forward_exec` answered LOW (callers only in `head_request.rs`), `forwarder::plan` answered UNKNOWN (name ambiguous). Both are weak proof; the full gate in phase 5 carries the weight.
