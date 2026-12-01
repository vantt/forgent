# Park note: git dead-writer plan

Parked on 2026-12-01 at 12:54 by the owner's order of 12:50, relayed by the supervisor. At most two plans run at once,
and Step 1b (plans 261201-1155 and 261201-1157) finishes before lanes 2A and 2B. The plan status is `draft` until
both Step 1b plans are `done`. No phase is landed; nothing is lost.

## Where wave 1 stands

Both phases of wave 1 have committed work on their own branches. Neither is landed, and the phase table still says
`ready`.

| phase | worktree / branch | commits on branch | state |
|---|---|---|---|
| 1 | `forgent-worktrees/261201-1203-git-settles-a-dead-writers-operation-itself-p01`, branch `git-settles-a-dead-writers-operation-itself/p01` | `41b6c05be3`, `c0f5ff0f9e`, `9c4faca0be` | review findings fixed; awaiting recheck review |
| 2 | `...-p02`, branch `git-settles-a-dead-writers-operation-itself/p02` | `b66f4a5f29`, `ce3dec2689` | step 4 fixtures added; two small findings open |

The footprint was widened by `packages/git/rust/src/land.rs` for criterion 1, landed on main as `cc0bce3c2b`.

### Phase 1

- **The record format is a sibling file, not an `Intent` field.** The writer process is recorded at `begin` as a
  sibling `.writer.json` in the locks directory, which older readers never scan. The reason is in
  `reports/phase-01-format.md`.
- **The record lives only while the chain is pending.** It is removed when the chain's outcome is written. Without
  that, retained-land release could judge a live writer dead once its short-lived `fgos land` process exited.
  Retained release therefore proves death through Identity only.
- **Catch-up was the last path around the proof.** The land catch-up (`land.rs` about 1306) bypassed the one proof.
  Commit `9c4faca0be` moves it onto the proof; the unit settled `pass`.
- **Not yet independently checked.** A recheck review of `9c4faca0be` and `c0f5ff0f9e` has not run, and the lead has
  not re-run `cargo test -p fgos-git` itself.

### Phase 2

- **Done as specified.** `LandPorts.writer_is_dead`, the deletion of `CommandRunner::writer_is_dead`, and Identity
  proof at every construction site all match the phase file.
- **Step 4 fixtures added.** `ce3dec2689` adds the killed-writer fixtures in `tests/land.rs` and
  `apps/fgos/tests/session_write_publish.rs`.
- **Still open:**
  - `session_write_publish.rs` about 404 copies the body of `writer_is_dead` from `git_incidents.rs` (one-door
    finding). Fix it in footprint, or record why it cannot be.
  - The test at `tests/land.rs` about 951 (`catch_up_passes_the_runners_dead_writer_proof...`) needs a behaviour
    name.
- **Not yet independently checked.** No recheck review of `ce3dec2689` has run, and the lead has not re-run the phase
  tests itself.

## Next step on restart

1. Set the plan `running` again. Reuse both worktrees (`git worktree list`), and run units with `--sync` to the trunk
   tip, because Step 1b plan 1157 touches `packages/supervision/rust/src/land.rs` (widen reported the overlap).
2. Run a recheck review of each branch against its phase file. For phase 2, send one fix unit for the two open
   findings.
3. Run the phase tests outside the unit sandbox, with the Cargo target directory outside the worktree:
   - `cargo test -p fgos-git --test incidents --test pending_op_liveness`
   - `cargo test -p fgos-supervision --test land`
   - `cargo test -p fgos --test session_write_publish`
4. Land each phase, set it `done`, then run wave 2 (phase 3).

## Run notes

- **Executor choice.** `decide` answers gemini for `code:implement`. The first two runs failed over to deepseek over
  pi and were stopped at the 10 MB output cap by streamed thinking deltas (`stop: output-limit`, no edits kept).
  Units since then prefer `claude` (a different provider) and passed.
- **A drift block, now cleared.** The first widen was refused with `land-backlog-index-failed`, because backlog item
  `p-adv35azsca` had drifted. The supervisor fixed it in `d013f2c318`.
