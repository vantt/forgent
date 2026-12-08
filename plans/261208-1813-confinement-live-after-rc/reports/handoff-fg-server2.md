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
