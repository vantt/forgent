# Land refusal recorded as friction (2026-12-11)

Hook: `apps/fgos/src/wiring/supervision/land_refusal.rs`, called once from `Verb::Land` in `supervision.rs`, the one place every land ends (head tickets run `fgos land --json`, so this covers tickets and direct calls).

Reused: the friction door (`fgos_observe::friction::record`), the record door and `span_record`, the `[code]` suffix `refused()` already writes, `observe-kinds.json`. Missing: a dedup-by-window entry (`record_unless_recent` in friction.rs), a step per code, and the ticket id inside the host verb (runTicket now sets `FGOS_HEAD_TICKET=<head folder>/<id>`; subject `run:<id>`, producer = head folder, else `land`).
`land-regenerate-failed` was already a named code (28 sites). Timeout value and binary size class are not available cheaply; not recorded.

Choices: window 30 min per (code, producer); every attempt still leaves a `fgos.land.refusal` metric (the count). Friction detail holds code, step, duration, branch; never the message (untrusted, may carry paths). `fgos.land.refusal` is a separate kind (not extra attrs on `fgos.land.attempt`) to avoid conflicting with branch a98e681b; `refused_code` was extracted from record_land_attempt, so that branch's edit there overlaps by a few lines. Follow-up: fold the step attr into `fgos.land.attempt` once both branches are on main.
Step is a code-to-step table (regenerate, gate, fast-forward, push, else prepare); not read from the land's real progress.
Impact analysis: GitNexus unavailable (no `.gitnexus`); cross-checked with rg (new functions only; one call site; runTicket env line).

## After merging main 1dc17afb22 (commit 8e00880963)
Conflicts: `Verb::Land` hunk (kept main's `land_record_root`; the refusal hook now takes that same `record_root`, so its own main-checkout lookup was removed) and `observe-kinds.json` (kept main's new attrs/kinds plus `fgos.land.refusal`). Fixed point checked: `cargo fmt --all` + `git-one-door-scan --write-census` twice, `git write-tree` unchanged (fa0eeb40); `merge-tree main <branch>` is clean and gives the same tree. No rule sources changed, so `build:skills` was not needed.
Tests (own target dir, debug off): `cargo test -p fgos-observe -p fgos-supervision -p fgos-run-supervisor` 997 passed, 0 failed (first run had 2 head_request tests fail only for a missing host binary, "build the host first"; after `cargo build -p fgos --bin fgos` and `--no-fail-fast` all pass); `cargo test -p fgos --bin fgos` 685 passed, 0 failed, 1 ignored; `node --test test/session-host/head-request.test.mjs` 103 passed.
