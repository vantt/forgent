# Closing report: plan 261204-1134-tiers-0-8-late-rows

Lead `head:lead-forgent-261204-1134-tiers-f3bc3`, 2026-12-05 (Asia/Saigon).

## Outcome

All seventeen phases are landed. The fifteen outcomes of `plan.md` are on main and in the active release
`069465880f` (built from `5a02783f2d`), except the lease-conflict rebind fix `f25bdca28e`, which landed after that
build and waits for the next release. The source rows are closed with their commits in the phase-12 land; four rows stay
open with a named remainder.

Release check on the integrated tree: the first run (ticket `c-42784-1796450565843`, tip `f20407a8e9`) had `npm test`
green and `cargo test --workspace` red on one case,
`confinement_cleanup::each_basic_probe_passes_on_a_sound_sandbox_and_fails_on_its_red_falsifier`
(`no-inherited-writable-fd must catch its red falsifier`). No Rust file differs from the green gate at `7bff86c655`,
and this case passed in the eleven earlier gate logs of the day. The broken variant passes when bwrap or `sh` fails to
start, which reads as a launch failure under load. The branch was then synced with main (`e0915a9d30`, which brings in
`f25bdca28e`) and the gate rerun as ticket `c-47294-1796452153513`: green at `e0915a9d30`, with `npm test` and `cargo test --workspace`
both exit 0.

The first land of the integration branch was refused `land-backlog-index-failed`. Rows cannot turn `done` while their
plan is still `running`, so the plan close travels in the same branch. The refusal also named a row of another plan,
`p-6haw7lnd3t`, which is untracked in the main checkout and handed to the supervisor.

## Phases and commits

| Phase | Landed | Rows |
|---|---|---|
| 1 process judge, unknown namespaces | `89d663a5d6` | p-3ufw4txiaf |
| 2 land dead before attempt | `30b190398b` | p-m5m2gjh2mt |
| 3 worktrees share the land target | `905692d06d` | p-np7smclwwk |
| 4 head start inline settings test | `159a6593e6` | p-v5qrb4kymb |
| 5 CI builds the host first | `8b1e014c87` | p-a5t3cpjiec |
| 6 plan close lands leftover reports | `ef6f531af9` | p-xeq6vfva6j |
| 7 tests leave no temp dirs | `1dca132cd4` | p-olifa4mlty, p-msgissf743, p-pbebee63t6 |
| 8 vanished cases fail | `0883aade84` | p-xmhizybucq |
| 9 addon staging | `e9eb44b4d7`, `ab6a93062e`, `7bff86c655` | p-lw2ozhscp5, p-3rynn6ad5a, p-t2dhvgxby5 |
| 10 test helpers | `f18c35ede6` | p-y4jpw2klyi, p-pif5xjrocn |
| 11 dead user manager event | `aac6449642` | p-qetjbjkmwr part 2 |
| 12 integrate and close | fixes `51a92f2e65`, `5bf4b5a828`, `094433d0e6`, `f61795e1b4`, `e677464074`, `81139e62bf`; rows and changelog in the `p12m` land | p-jsmlktofj4 (evidence), p-dc785743 (dropped) |
| 13 quarantine cleared on re-login | `6ff3140f17` | p-5tgrsqevy3 |
| 14 citation-drift land gate | `c7b8c7dcd2` | p-gfdhojihyf |
| 15 CLI time, read only | `549ce66135` | p-4cwsrjwf5f |
| 16 unit-run reliability, read only | `590674bc61` | (input to 17) |
| 17 unit-run reliability fixes | `7c5e531e23`, `f25bdca28e` | p-ufhofv22m3, p-atqxw6gly4 (both stay open) |

## Phase 17 after the live proof

The first live proof (`reports/phase-17-report.md`, Live proof) passed on claude, glm and a deepseek long brief. The
phase-12 docs units then ran three more long briefs on deepseek/thehive, and all three hit the 35-minute soft deadline.
One of them showed a defect in the phase-17 walk: after the timeout, the walk went to deepseek/openrouter, whose lease
was refused (quarantined), and the lease-conflict rebind bound deepseek/thehive again. The cause is that the rebind
carried no `tried` set. Fixed in `f25bdca28e` (`reports/phase-17-fix-a-report.md`, proof
`a_lease_conflict_rebind_carries_what_the_seat_already_tried`). A review found one medium trade-off in that fix: a lease
conflict after an account rotation on the same candidate now skips that candidate's remaining accounts. It was
deferred to the new row p-2bkxg66zki, because the direct fix can disagree with the replay legality on resume.

Route order (phase-17 step 4): the restore request q-hmffpruio3 was withdrawn. One passing long brief against three
timeouts does not meet "the deepseek route finishes long briefs", so claude stays first for `code:implement`
(`ce8a0f00dc`).

## Debt-ok criteria

- **4, disk no longer fills from per-worktree targets: a wait.** It needs a day of live runs on release `069465880f`
  (active since 2026-12-05 02:57Z). The size of the worktree target directories was not read in this session.
- **6, the next ubuntu CI run green on the containment job: met.** Run 47444364294 (land of p12g, 2026-12-04 23:09Z):
  `containment (ubuntu-latest)` passed. The windows and macos jobs fail on clippy and on the host build; those rows
  (p-255ethjzzt, p-j3hk6ybfvs) are left out of this plan.
- **18, a higher ok rate per route over a later window: a wait.** Since activation the window holds the three proof
  units (all ok) and the phase-12 units (deepseek timed out three times, glm finished one). p-ufhofv22m3 stays open on it.

## Rows left open

| Row | Remainder |
|---|---|
| p-qetjbjkmwr | part 1, a memory limit for heavy runs: an owner pick on the budget |
| p-ufhofv22m3 | criterion 18, the later metrics window |
| p-atqxw6gly4 | the deepseek route still times out on long briefs |
| p-xfydaawll4 | the Gemini model ladder: an owner pick; both Gemini pools are quarantined on quota until 2026-12-08 |
| p-2bkxg66zki (new) | lease conflict after a same-candidate rotation, from the review of `f25bdca28e` |

## Left-out table

Unchanged since the plan was written: none of its rows was taken up here. They stay with the secretary for placement.

## Out fixes of the phase-16 list (for the secretary)

1. A host-side, same-input `dispatch explain` replay to confirm which accounts are declared, plus "unavailable-confined"
   wording in a confined explain (`apps/fgos/src/wiring/dispatch_decide.rs`).
2. Brief and permission repairs for Claude's verdict-blocked claims (74 permission, 23 needsWrites); p-vxklimatrs is
   already an owner pick.
3. The Gemini model ladder (p-xfydaawll4).
4. A shorter route-specific give-up bound or a semantic-progress detector instead of the 35-minute ceiling. Today's
   three deepseek timeouts are new evidence for it.

## For the owner (RUL104: ideas to add, only after you choose)

- **A memory budget for heavy runs** (p-qetjbjkmwr part 1). Problem: heavy test and cargo runs exhausted the machine.
  Benefit: one bounded run per budget instead of incidents.
- **A semantic-progress give-up for long agent runs.** Problem: three deepseek long briefs today each spent the full 35
  minutes, about 105 minutes in total, and produced nothing to land. Benefit: a stalled seat hands over in minutes.
- **The /tmp EDQUOT and the projections under `.fgos` in a worktree** (p-q7rjys3wgu, p-2ti4sg4kph). Each row names two
  directions; one changes a `protectedConfigPaths` key.
- **The subagent model or a name map for lower-case `bash` tool calls** (p-xd3yfovkgm).

## For the supervisor

- Phase 6 is active in release `069465880f`, so the host step "land the untracked report files that closed plans left in
  the main checkout" can run now.
- Worktrees of this plan, every branch already on main: `261204-1134-tiers-0-8-late-rows-p03`, `-p12`, `-p12c`, `-p12d`,
  `-p12f`, `-p12h`, `-p12j`, `-p12k`, `-p13` and, if its land keeps it, `-p12m` (`-p17b` was removed by its land). `p12` holds only a regenerated
  mutation census, and `p03` and `p12j` hold report copies that are on main or in this plan directory. Remove them with
  `fgos worktree remove --delivered-to main`.
- The row p-2bkxg66zki and its `plans/backlog.md` index line sit uncommitted in the main checkout after a door timeout
  (event `58f8d7f6e1b0e13a`).

## Open questions

- q-kvn3wc5dbv (land phase 14 yourself) is moot: phase 14 landed as `c7b8c7dcd2`.
