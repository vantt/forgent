# Rows still open under a done plan

Scanned again on 2026-12-15 at `8afcb2feac`: every plan with `status: done`, every `p-` id in its `source` that is not
under `keepOpen`, and the row's status in `fgos backlog show`. The scan found the same 22 plan-row pairs and 20 rows as
`plans/261215-1953-fast-p-5lz7q2w5ub/reports/lead-261215-1959-fast-lane-escalated.md`. Nothing is new and nothing is gone.

Three of the 20 rows are finished and 17 are open on purpose. A row is `finished` only when every part of its "Done when"
has evidence. In doubt it stays open, because a closed row cannot be reopened.

## Close after activation

To run on the first activated release that carries this plan, one call per row. The executor is the supervisor.

| Row | Plan | Evidence | Call |
|---|---|---|---|
| p-35tyozig4z | 261215-1907-fast-p-35tyozig4z | `cargo fmt --all -- --check` exits 0 at `8afcb2feac`. The `cargo fmt` step is green in CI runs 49537593384 and 49543390218. `ddd197a2b4` changed only formatting in the two files, plus the regenerated census. | `fgos backlog set p-35tyozig4z --status done` |
| p-ul4fzg7m7f | 261215-1738-fast-p-ul4fzg7m7f | `dbd379398b` changes one `@fgos:doc` line. `test/config/committed-config-render.test.mjs` belongs to shard 4 of 5 (computed with `selectShard`), and that shard is green in CI run 49543390218 on `2e882e7999`. | `fgos backlog set p-ul4fzg7m7f --status done` |
| p-w5meuxhkgy | 261215-1038-land-ignored-collision-bounded | `7b452a5aa4` and `5ac4e6cedb`: land reads only what it compares, and a `git-output-limit` refusal names its Git read. Both over-bound tests fail on the older source and pass now (closing report, criteria 1 and 2). Both kinds of land passed on the activated release (program board log, 2026-12-15 14:45). The last `git-output-limit` friction record is 10:07 (+07) that day, before the first land. | `fgos backlog set p-w5meuxhkgy --status done` |
| p-5lz7q2w5ub | this plan | Waits for this plan's own close, and for the rows above to read `done`. It is not one of the 20. | `fgos backlog set p-5lz7q2w5ub --status done` |

## Open on purpose

Each row is listed under `keepOpen` in every `done` plan named here.

| Row | Done plans that cite it | What is missing |
|---|---|---|
| p-oqs75qwyco | 261124-1853-confinement-to-rust | A peers head started by `fgos session start` with `--unshare-pid`, and the test that it cannot signal a host process or write another session's registration. The closing report says the row stays open. |
| p-xz3rns7o52 | 261125-2137-domain-agnostic-item-component | Its literal "Done when" (a settled discussion handed to a planner) is met. The work it asks for was split in three, and two parts are not built: plan 261205-1429 is `draft`, and plan 261205-2218 is `ready` and cites this row, so it closes the row when it finishes. |
| p-pjc36yau3r | 261202-0538-tier-0-process-and-shared-leaves-one-door | A clean Windows clippy with a CI job that gates it, or a recorded decision not to gate it. The row's note of 2026-12-03 keeps it open. |
| p-fzuhplcgan | 261202-1059-tier-1-identity-config-holder-lock-one-door | `packages/config/rust/src/lib.rs` still has its `T2-workspace` exception in the component authority model. |
| p-4vrkzdsrop | 261202-1059-tier-1-identity-config-holder-lock-one-door | `packages/identity/rust/src/lib.rs` still has its `T2-workspace` exception. |
| p-5tpnkvzorq | 261202-1059-tier-1-identity-config-holder-lock-one-door | The herdr-transport crate root exception. The closing report keeps it open with the two rows above. |
| p-2bs36vzzlc | 261202-1059-tier-1-identity-config-holder-lock-one-door | The test now picks the entry by its handle. Repeated passes on windows-latest were not observed. |
| p-fimvrao5qk | 261202-1059-tier-1-identity-config-holder-lock-one-door | One read of the marker remains: `bin/fgos.mjs:3233` still decides on `FGOS_CONFINED`. |
| p-w26qcthj37 | 261203-0800-tier-2-git-terminal-rotation-one-door | The census scan does not finish in a read-only seat sandbox, because addon staging fails first. |
| p-jjusaqtge3 | 261203-0800-tier-2-git-terminal-rotation-one-door | The `#[ignore]` reason in `mint.rs` gives a candidate cause and says it is not proven. The init WAL case has no named cause. |
| p-gu5u2zrj35 | 261203-1159-tier-4-run-supervisor-launch-gate-mailbox | The code landed in `1fddd99e7e`. No live pi or omp head has been typed to or woken. |
| p-ychq22hffn | 261203-1922-tiers-0-3-late-rows | The windows-x64 addon result, and the power-loss runs on APFS, NTFS and WSL2. The owner kept these platforms in scope on 2026-12-04. |
| p-lkankv25yz | 261205-1653-stabilize-speed-resources-and-flaky-tests, 261208-1033-full-gate-green-under-load | Neither ten full-gate passes under load nor a proven cause for each named test. |
| p-gjurdvd6a7 | 261205-1653-stabilize-speed-resources-and-flaky-tests, 261208-1033-full-gate-green-under-load | Two gates meeting were not observed. Plan 261208-1153 withdrew that phase and already lists the row under `keepOpen`. |
| p-jeiiqpugwc | 261208-1813-no-waiting-on-people | The two-pane test exists. The writer that mixed another seat's output into a lead's pane was never found. |
| p-pe3zvyr3sk | 261213-0816-stop-self-congestion | The gate now queues on the full-suite lock. No three consecutive release runs under two live leads are recorded, and no ticket ids are linked in the row. |
| p-7svdtjfsij | 261213-0816-stop-self-congestion | `/tmp` of a confined head is on disk since `dee0cfb63d` (`df` in this lead's sandbox shows ext4). Not shown: task outputs cleaned on rotation, and an 8-hour lead under a stated cap. |
