# Plan close: confinement live after-table

Status: done (2026-12-09). Owner answer to `q-wq56vloqrf`: A, close now as named debt.

## What ran

All live rows ran on release `v0.2.0-rc.15` (digest `sha256:ea6b6ada…3b169`, tip `aa2ddaddc0`, which contains
`180703e57d`; `reports/activation.md`). Heads were started and stopped by the owner's session.

| Row | Result | Evidence |
|---|---|---|
| Ancestry gate | met | `reports/activation.md` |
| Head-grant probe, both heads | 5 failed rows in each, the same five; none cage-caused | `reports/probe-*.json`, `reports/live-rows-*.md` |
| cargo smoke, both heads | pass, 11 passed; per-head `targets/head-head_<role>-live-after-rc` | `reports/live-rows-*.md` |
| npm smoke, both heads | fail: `EROFS` on `.fgos/runtime/git-addon`, no test ran; passes outside the cage (26) | `reports/live-rows-*.md`, `reports/no-cage-baseline.md` |
| friction record, both heads | pass | `reports/live-rows-*.md` |
| mailbox send | supervisor to secretary pass; secretary to supervisor not sent (no live supervisor head then) | `reports/live-rows-*.md` |
| questions answer | secretary pass; supervisor refused as expected (`verb-not-granted`) | `reports/live-rows-*.md` |
| Two-peer spike | LIVE on 2.1.340: messages work both ways with and without `--unshare-pid` | `reports/two-peer-spike.md` |

## Criteria

1. [core] Met.
2. [core] Named debt: 5 probe rows fail in both heads (three verbs without a planned call and a non-tunable
   `watcher tune` key, owned by `p-dmuwwx53qu`; the `session start` identity timeout, which fails outside the cage too,
   owned by `p-u7t6ws4ezy`).
3. [core] Cargo half met. npm half named debt, a real cage finding owned by `p-sqoycz664j`, whose done-when now carries
   the rerun in confined heads.
4. [core] Friction, questions answer and supervisor-to-secretary mail met; the secretary-to-supervisor mail is named
   debt, rechecked by `p-sqoycz664j`.
5. [core] Met: LIVE result in `reports/two-peer-spike.md`; `p-oqs75qwyco` stays open (rerun with the real peers head
   launch before closing; verdict for the supervisor, not edited here).
6. [core] Met: after table filled in `plans/261124-1853-confinement-to-rust/reports/integration.md`, every failed row
   explained and pointing to its fix row.
7. [debt-ok] Met: the probe and identity-timeout failures were compared with runs outside the cage and have their rows.
8. [core] Met: `p-dtvtgigpcf` and `p-mle4cta4rt` closed in this land.

Narrowing of criteria 2, 3 and 4 to named debt was approved by the owner (`q-wq56vloqrf`, option A).

## Cleanup

No phase worktree of this plan remains after the land. The spike's `/tmp/spike-pair` remainder is the owner's to
remove (per `reports/two-peer-spike.md`). The `head-<role>` build directories stay (their budget is a separate row).
