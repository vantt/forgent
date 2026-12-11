# Land refusal recorded as friction (2026-12-11)

Hook: `apps/fgos/src/wiring/supervision/land_refusal.rs`, called once from `Verb::Land` in `supervision.rs`, the one place every land ends (head tickets run `fgos land --json`, so this covers tickets and direct calls).

Reused: the friction door (`fgos_observe::friction::record`), the record door and `span_record`, the `[code]` suffix `refused()` already writes, `observe-kinds.json`. Missing: a dedup-by-window entry (`record_unless_recent` in friction.rs), a step per code, and the ticket id inside the host verb (runTicket now sets `FGOS_HEAD_TICKET=<head folder>/<id>`; subject `run:<id>`, producer = head folder, else `land`).
`land-regenerate-failed` was already a named code (28 sites). Timeout value and binary size class are not available cheaply; not recorded.

Choices: window 30 min per (code, producer); every attempt still leaves a `fgos.land.refusal` metric (the count). Friction detail holds code, step, duration, branch; never the message (untrusted, may carry paths). `fgos.land.refusal` is a separate kind (not extra attrs on `fgos.land.attempt`) to avoid conflicting with branch a98e681b; `refused_code` was extracted from record_land_attempt, so that branch's edit there overlaps by a few lines. Follow-up: fold the step attr into `fgos.land.attempt` once both branches are on main.
Step is a code-to-step table (regenerate, gate, fast-forward, push, else prepare); not read from the land's real progress.
Impact analysis: GitNexus unavailable (no `.gitnexus`); cross-checked with rg (new functions only; one call site; runTicket env line).
