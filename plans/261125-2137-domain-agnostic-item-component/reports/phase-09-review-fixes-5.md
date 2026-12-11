# Phase 9: fifth review (sixth unit brief)

The review of the fifth unit (`8dd7fff96f..048844198c`) confirmed items 1-6 of `phase-09-review-fixes-4.md` done as
written: one identity door, resolved once per land, carried through load and settle, fail-closed when unresolvable;
every run green (`session_write_publish` 31, `backlog_door` 17, `backlog_add` 20, `questions_head` 14,
`questions_hook` 5, `questions_verb` 6, `fgos-supervision` land 163, fmt clean); no owner misclassified. Keep all of it.

One premise of that brief was false, and the lead corrects it here (decided inside the plan's frame). A confined head's
`land` and `session write` are `policy: node` rows (`packages/session-host/contracts/head-permissions.v1.json`): the
run supervisor performs them outside the sandbox, and the agent CLI is its child, not its ancestor. So
`agent_in_ancestry` from the process's own PID finds no agent, and `IdentityCaller` resolves a head session
(`FGOS_SESSION_ID` survives the scrub) with `is_agent: false`. A confined lead can then import a person-only
transition by a hand edit at land. The same hole exists for forwarded `fgos backlog add`. In a "Sixth unit" section of
`reports/phase-09-land-render-and-reverse-load.md`, say what you did per item and name its proof.

## Blocking

1. **A head session is an agent, in the one door.** In `portfolio::question_ports::build`
   (`apps/fgos/src/wiring/portfolio.rs` ~2280), `is_agent` is true when `caller_is_agent(tree, pid)` is true, OR the
   resolved session holds any role of a head, lead or worker (`head:`, `lead:`, `work:` prefixes, the role vocabulary
   the session host already writes), OR a head persona is set (`FGOS_HEAD_PERSONA`, already read into `persona`).
   These only raise a caller to agent, never lower one. No new marker, file or env variable. This closes the hole for
   the checkpoint and for every other caller of the door (`backlog add` forwarded, questions).
   Proofs, in the file that owns the door's behaviour (the existing owner of `IdentityCaller` / `build` proofs; find it
   with `rg -n "caller_is_agent|IdentityCaller" apps/fgos/tests`): a resolved session holding a `head:` role with no
   agent ancestor is an agent; a session with a head persona and no agent ancestor is an agent; a plain registered
   session with a readable own PID and no agent ancestor is a person (the person half nothing proves today). Then one
   wiring proof in `apps/fgos/tests/session_write_publish.rs`: a land whose resolved caller holds a `lead:` role and no
   agent ancestor refuses a hand edit `paused -> in-flight`.

## Should-fix

2. **S1.** Move the `UnreadableTree` proof of `caller_is_agent` (`apps/fgos/tests/session_write_publish.rs` ~3498-3515)
   to the file that owns the door's proofs (item 1), next to the new ones.
3. **S2.** `packages/supervision/rust/src/land.rs` ~4033-4045: refuse a non-UTF-8 tree entry only when it is a path the
   land actually looks up; an unrelated non-UTF-8 file name elsewhere under `plans/` is skipped, so it cannot stop every
   land. Keep the `Ok(None)`-for-a-listed-OID refusal. Adjust `land_refuses_when_pending_or_base_blob_read_fails`.

## Nit

4. **N1.** `apps/fgos/src/wiring/session_write_publish.rs` ~689: the unresolved fallback keeps the machine id when it
   can be read.

Run `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --test session_write_publish --test
backlog_door --test backlog_add --test questions_head --test questions_hook --test questions_verb` plus the test file
that owns the door's proofs, `cargo test -p fgos-supervision --test land` (about 4 minutes; let it finish), and
`cargo fmt --all -- --check`, and report counts.
