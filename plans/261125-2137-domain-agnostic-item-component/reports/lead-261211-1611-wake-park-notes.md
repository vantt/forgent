# Lead notes, 2026-12-11: phases 8b, 9 and 12 parked

**Status:** nothing of this plan can run. Phases 8b and 9 are reviewed, tested and committed on their branches, and wait on
the git door's branch land. Phase 12 is code-complete and waits on an instruction render. Phases 11, 13, 14, 15, 16 and 17
wait on phase 9.

## Phase state

| phase | branch tip | state | lifts |
|---|---|---|---|
| 9 | `domain-agnostic-item-component/p09` dd13bfab93 | 7 units over 5 review rounds, plus two gate fixes. The last review found no blocking issue. `land` 163, `session_write_publish` 33, `supervision_verbs` 51, `portfolio` 4, `backlog_door` 17, gateway 28 passed. | supervisor: branch land fails `prepare: git-output-limit` (events c44e58cf4378f83b, d3a3fef371a29bc6) |
| 8b | `domain-agnostic-item-component/p08b` c699fda664 | 4 units. The review found no blocking issue; both should-fix findings are fixed. 137 Rust tests and 57 Node tests passed; the manifest and routes match their source (`export-command-selectors --check`). | same as phase 9 |
| 12 | `domain-agnostic-item-component/p12` 957ac33d8d | 3 units. The schema is checked per verb against the command manifest, with answer shapes and refusals from the door. `backlog_door_schema` 2 passed. | q-eiocqdtu5u: render `AGENTS.md`'s managed block and `.fgos/instructions/effective/rules.json` (needs the native addon) |

Every phase that was split into fix units keeps a brief in `reports/phase-NN-review-fixes*.md` and a per-unit section
in `reports/phase-NN-*.md`.

## Decisions taken inside the frame (reported, not asked)

- **Phase 9, writer of a reverse-loaded edit.** The land resolves its caller once, through the identity door every other
  `fgos backlog` write uses, and carries that caller into load and settle. The caller is an agent when the process
  ancestry check says so, when its session holds a `head:`, `lead:` or `work:` role, or when it carries a head persona.
  When the caller can't be resolved, it counts as an agent. These signals only ever raise a caller to agent, never lower one.
  Why: a confined head's `land` runs in its run supervisor (`policy: node`), where the agent CLI is a child, not an
  ancestor.
- **Phase 9, gateway.** The detached gateway drops the session-id variables (`fgos_identity::resolve::ENV_ORDER`) and
  `FGOS_HEAD_PERSONA`. Otherwise an owner answering through the gateway would be refused as the agent that started it.
- **Phase 8b, release.** A claim release deletes its ref with `--force-with-lease=<ref>:<checked tip>`. That is a
  compare-and-delete: stricter than the plain delete it replaces, and it never forces. It keeps q-zgdzw5lgfm's scope
  (no force push, no taking over another machine's claim).
- **Phase 8b, footprint widens (criterion 16):** `packages/git/rust/src/{publication,remote,wal}.rs`,
  `packages/git/rust/tests/{publication,wal,refs_remote}.rs`. **Phase 9 (criterion 2):** `packages/git/rust/src/land.rs`,
  `packages/git/rust/tests/land.rs`.

## Backlog row to open (the door timed out)

`fgos backlog add` answered `lock-busy` twice, then `verb-timeout`. Open this row when the door answers:

- **title:** Recover a claim ref left without its claim fact
- **why:** `fgos backlog claim` pushes `refs/fgos/claims/<kind>/<id>` first, and appends the claim fact only after the push is
  acknowledged. If the push result comes back unknown, or the process dies between the push and the append, the ref exists
  on origin with no fact. A retried claim then refuses `held-claimed:<self>`, and `--release` fails because no fact
  exists. Only `--advance` on the same machine recovers it, and that path is not documented.
- **done when:** a claim ref with no matching fact on the holder machine is either adopted as the fact or released by
  one documented verb, proven by a test that kills the process between push and append.
- **area:** work-state, **priority:** P2.

## Friction recorded

`provider-quota-no-failover` (the claude account ran out of quota with no failover), `sync-conflict-wal-corrupt` (a
`--sync` that hit a conflict left the merge open), and `land-prepare-git-output-limit`.
