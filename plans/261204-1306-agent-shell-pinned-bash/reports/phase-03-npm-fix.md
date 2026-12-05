# Phase 3 — npm test fixes after the `agent-shell-pinned` doctor row

The new row fails in a project without a shell pin, which broke four npm tests. Fixes:

1. `test/rust-host/closing-block.test.mjs` — `withHostPackagingRows` now also writes `.claude/settings.local.json` with
   `env.CLAUDE_CODE_SHELL` naming the host's real bash (`/bin/bash` or `/usr/bin/bash`), so a clean project carries
   what a clean install has. The assertion is unchanged.
2. `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` — Data Dictionary #7 lists
   `agent-shell-pinned`; the count line now reads 122 checks (109 native, 13 bridged). Fixes unchanged (31).
3. `test/setup/registrations.test.mjs` — the count test title and assertion go from 108 to 109 Rust rows (fixes stay 30).
4. `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` — regenerated with
   `node scripts/render-doctor-howto-tables.mjs` (no hand edit).

Run:
- `test/setup/registrations.test.mjs`: 54 pass, 0 fail (covers items 2, 3, 4).
- `test/rust-host/closing-block.test.mjs`: 8 fail in this sandbox, all at `fgctl init`, before the doctor tail:
  `git-predecessor-writer-live: process scan unavailable or incomplete: the scan runs inside a PID namespace that hides
  the host's processes; run it from the host`. Test 5 then fails with "no active runtime found" as a knock-on. The
  fixture fix (item 1) is therefore NOT verified here; run this file from the host.
