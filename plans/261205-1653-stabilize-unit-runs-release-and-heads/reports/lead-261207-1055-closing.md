# Closing report: plan 261205-1653 (A1, stabilize unit runs, the release run and two head doors)

Lead: head:lead-forgent-261205-1653-stabil-262cf. Written 2026-12-07. Run notes:
[lead-261206-0739-wave-1-notes.md](lead-261206-0739-wave-1-notes.md).

## Outcome

All eleven code phases landed on main. Gate 3 (c-44036, tip 40108bd213) failed for two causes: one test of this plan, fixed at d61652c26c; and the shared release cargo target poisoned by test/rust-host/fgctl-stage.test.mjs (supervisor event aec28ed972945550, cleaned 2026-12-07 12:05). Gate 4 (c-1467, main c618128888): npm test green; cargo failed only the_shell_that_launched_the_upgrade_does_not_block_it, an unreadable unrelated process in its scan (class of p-k4tf5aerpc). Gate 5 (c-3966) died on a full disk (ENOSPC, row p-owuhoifa2p). Gate 6 (c-8235, main 501c03ed54) is the gate of record for the close. Row closures and changelog land with the plan going done.

## Rows

| Row | Status | Evidence |
|---|---|---|
| p-45ttz25w25 | done | phase 1, `22bc71cffe` (`apps/fgos/src/routing.rs` tests) |
| p-pkznweczr4, p-2bkxg66zki, p-wqmjucpx44 | done | phase 2, `a6b200fdab` (`tests/unit_run.rs`, `tests/accounts.rs`) |
| p-i2nsdjgwuz | done | phase 3, `57ec4ec2eb`. `refresh_ahead` already answers `fresh outside-window` before any account lock when the login outlives seat timeout + probe + margin; the owning test in `tests/credentials.rs` now proves it with a busy lock. The first unit's flat 120 s window and background renewal were dropped in review: never reached in production, and in conflict with the seat-timeout life check. |
| p-d3vxsgz6to | done | phase 3, `57ec4ec2eb`; `reason_code` moved into `account_probe.rs` and used by both legs |
| p-z5swnbvzm2 | done | phase 4, `e135932a71` (`scoped_commit_sync.rs`, `docs/platform/git/spec.md`) |
| p-ate7pcs23w | done (code); live half debt | phase 5, `0150b67dee`; report `phase-05-claude-round-trusted.md`. The live no-prompt round waits for a release carrying `0150b67dee` to be activated: this plan's 9 claude rounds on 2026-12-07 ran on the older activated release, so they prove nothing about the fix. |
| p-lqjyc7umub, p-h2bwtllngz, p-oimxdmixfn | done | phase 6, `58d082812c` (`golden_executor_model.rs` vectors, doctor row) |
| p-fgi5l7xhzn, p-xfydaawll4 | done (code); live half debt | phase 7, `2fff80fdaf`. A gemini unit on the new ids waits for the quota hold (2026-12-08). The machine-wide `~/.fgos/config.yaml` gemini rows (about lines 198-226) are the owner's file. |
| p-dkkodseo63 | done | phase 8 report, owner answer `q-447cqc3vz5` A (leave the cage) |
| p-or42hivv6m | merged into p-dkkodseo63 | same cause |
| p-xagoeec2i4, p-yfpixqfmdq | done | phase 9, `835aa5612a` |
| p-qejablaj6w | done (code); live proof waits for the owner's argv (q-vvqehavlt2 answered A, 2026-12-07) | phase 9, `835aa5612a` + `5748c34e69` + `af4ba72fba`: recipe key `release.stage`, apply gets `FGCTL_FROM`, `release-run-needs-source` refusal |
| p-sh2geqn5zz, p-zqhl44dv3e, p-yzt2tjdtfi | done | phase 10, `3162c89b15` |
| p-ufv3u65p3s, p-vxklimatrs | done | phase 11, `8632d54eae` + `80bab3b416` (production review hold through decide) |
| p-l342hyqutt, p-avjhx3gxas, p-c3a41d07 | closed | already done on main; evidence in the plan's evidence paragraph |
| p-a5m3ezs4v4 | done | 0 widen commits among 322 main commits since 2026-12-05 07:47Z: this plan's three widens on 2026-12-07 reached main inside its own checkpoint `6b17fcf119`. Planners under-trace: 7 of this plan's 11 phases needed a widen (2, 3, 5, 6, 9, 10, 11). |
| p-ufhofv22m3 | open | `fgos metrics runs`: after 07:47Z 146 ok of 311 (47%; claude 141/221, deepseek 5/63, glm 0/27); the two days before 238 of 516 (46%). No improvement yet. |
| p-ogziciqtrb | open | `session-no-result` wakes 2026-12-06 (after activation): 575, of which 553 ended with nothing to do (false by the README rule) and 22 started something; 2026-12-04 (before): 574, 109 started. |
| p-rruuyqwz3o | open | supervisor live check 2026-12-07: `mailbox send` reached this lead (was `unknown-name`); `session type` was refused `target-not-stuck` (a stuck-session guard, not `no-cli-profile`). The row's test is not shown. |
| p-d2dc4f2e, p-4bkfiw7d3j | open | this plan's 9 launches on 2026-12-07: 9 started, none lost the foreground, no brief typed into a shell; the 20-run check and the reproduction tests are not done |
| p-atqxw6gly4 | open | reorder clause half met: `code:implement` runs claude first (`ce8a0f00dc`), but `code:test` and `code:refactor` still try gemini then deepseek, and deepseek settled 5 ok of 63 since 07:47Z |
| p-47dtc3qfi5 | open | waits for the first real release after this plan |

## Named debt (debt-ok criteria not met inside the plan)

- Criterion 7 live half: one gemini unit on the new ids after the quota hold lifts (2026-12-08); the machine-wide gemini rows are the owner's.
- Criterion 5 live half: one claude `--writes` round with no trust prompt, after a release carrying phase 5 is activated.
- Criterion 13: the live rows above stay open with their counts.

## Owner request (one, batched)

Release runs need the protected `release.stage` key before they apply the checked tree. The activated release
predates the key, so first activate a release built from main by hand once, then set the key:

```sh
cd /home/vantt/projects/forgent
cargo build --release --workspace
node scripts/build-rust-distribution.mjs --out /tmp/fgos-stage-main
fgctl upgrade --from /tmp/fgos-stage-main
fgos config patch plans/261205-1653-stabilize-unit-runs-release-and-heads/reports/release-stage-patch.yaml --reason "release runs stage the checked tree (owner answer q-k3mfipgecd A)"
```

Until the key is set, a release run on a release that carries this plan exits at apply with
`release-run-needs-source` and runs its rollback instead of installing the newest published release.

## Additions for the owner (not done; RUL104)

1. **Move head start to Rust.** Problem: the planner-to-draft binding (`src/session-host/head-plan.mjs`) stays in Node because only the Node head-start and head-request doors call it. Evidence: phase 11. Benefit: one door in Rust, and the binding can move with it.
2. **A give-up rule for a stalled seat.** Problem: a seat that stops making progress waits for the run timeout. Evidence: p-atqxw6gly4 (deepseek long briefs). Benefit: a stalled route fails fast and the next route gets the unit.
3. **Stage for irreversible releases.** Problem: staging runs only for reversible recipes (the recipe refuses `stage` without `reversible`); an irreversible release is still applied by a hand-run `fgctl upgrade` that resolves its own source. Benefit: the owner's apply would take the checked tree too. Cost: keep the staged directory alive until the owner answers.

## Candidate backlog rows

- **The land gate does not parse the config standard and schema when a branch edits them.** On 2026-12-07 this plan
  landed `release.schema.yaml` with a plain YAML scalar containing `: ` (`5748c34e69`); the fgos config parser refused
  the file and every working-tree fgos call failed for about 40 minutes until `81186b9cc9`. Done when a land that
  changes `core/config-standard/**` or `core/config-schema/**` is refused with the parser's position when the files
  do not parse. `fgos backlog add` refused it as a near-duplicate of p-hp7nru5cwz (config.yaml lagging the standard),
  a different fault; the secretary can open it.
- **A sync-only unit with no conflict settles `execution-failure`** although it merged and committed (five cases in the
  run notes).

## Deferred review findings

Listed in the run notes (phases 1-11), none blocking.
