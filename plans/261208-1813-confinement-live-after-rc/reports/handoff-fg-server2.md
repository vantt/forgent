# Hand-off: what remains and who runs it

Done here: phase 1 (`activation.md`), the no-cage baseline (`no-cage-baseline.md`).

Remaining, all needing the activated rc.15 release and head sessions that only the supervisor may start (this plan's
non-goal: no head started by hand):

1. Phase 2 and phase 3 in parallel: supervisor starts `fgos session start supervisor --name live-after-rc` and
   `fgos session start secretary --name live-after-rc`; each head follows its phase file and writes
   `probe-<role>.json` and `live-rows-<role>.md` here.
2. Phase 4: two-peer spike with temporary `CLAUDE_CONFIG_DIR`/`XDG_RUNTIME_DIR`, fill the after table in
   `plans/261124-1853-confinement-to-rust/reports/integration.md`, close `p-dtvtgigpcf` and `p-mle4cta4rt`.

Plan status stays `draft`; the wait condition is met (see activation.md), so it can be admitted for the supervisor.

## Update 2026-12-08 23:50: phases 2, 3 and spike steps 1 and 3 ran

Heads were started and stopped by the owner's session (this machine has no secretary or supervisor). Results are in
`live-rows-*.md`, `probe-*.json`, `two-peer-spike.md`, and the after table in `integration.md`.

Open for the land machine or the owner:
1. **npm smoke fails in the cage** (`EROFS` on `.fgos/runtime/git-addon`): real cage finding, needs its own backlog row.
2. Probe gaps: no planned call for `session save`, `release check`, `supervisor widen`; `watcher tune --set enabled=1` is not a tunable key (probe is owned by plan 261124-0004).
3. `session start` identity lookup takes 15-25 s here against a fixed 20 s limit (`src/session-host/head-start.mjs:160`), also without the cage: row for the owner.
4. Spike step 2 (two live Claude sessions, with and without `--unshare-pid`) needs a throwaway Claude login: owner's choice, spends a live account.
5. `p-dtvtgigpcf` and `p-mle4cta4rt` were not closed (criteria 2, 3 and 5 unmet).
