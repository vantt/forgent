# Phase 11 report: the T9 specs say what the code is

## Done

Packaging spec (`docs/platform/packaging-distribution/spec.md`), each claim checked against this branch:

- Header: design status `Accepted`, implementation status names the live Node rows bridge (the registry holds seven
  entries owned by `bridge:S6b` and seven by `bridge:S7`; none by S5 or S6a), `Last reviewed: 2026-12-04`.
- Section 6: the bridge steps are "S6b or S7", and the bridge file `src/setup/doctor-bridge.mjs` is live until the last
  bridged row leaves (it no longer says "S7 deletes the bridge" as if it were gone).
- `fgos setup` text: the hook paragraph and the concern-map row no longer describe setup as a live or deprecated verb;
  it is retired (the section already said so elsewhere).
- Hooks (phase 1): same guards on every CLI, absolute shim path, shell rows pass when the shim is missing, the OMP/Pi
  extension refuses (`agent_hooks.rs` `guarded_script`, `runGuard`).
- Fetch (phase 3): a base URL with no `FGCTL_VERSION` is refused by `fetch.rs`, `install.sh`, `install.ps1`;
  `fgctl upgrade` judges the `fgctl` in the install directory (`fgctl_refresh.rs`).
- Init (phase 4): `root.json` goes through the durable-file door (`init.rs`).
- Timer and activated release (phase 2, 5): stated once in a new paragraph of section 6 (`timer.rs`
  `refuse_unsafe_unit_values`, `activated_host_bin`, with the known gap that it does not follow the launcher's digest
  lookup); shell integration refuses a committed shim; doctor on an unactivated project says activation comes first;
  row `shell-rc-source-lines-live`; one frontmatter reader `skill_stamp::cut_frontmatter` (phase 6).
- `fgos worktree targets [--reap]` and the `worktree-dirty-preserved` refusal (phase 14).

`ui-spec` and `herdr-web-dashboard` headers: both carry a "Folded into" line. The herdr-web-dashboard one says what
`fgos-gateway` is today: a detached daemon with a machine token, port, bind and optional Cloudflare Access check; the
`/v1` REST API, the MCP `search`/`execute` tools at `/mcp` and the embedded web dashboard bundle; and the `herdr-dashboard`
TUI and `herdr-transport` as its neighbours.

No new document was added; each claim grew the unit that carried it.

## Verify

`node --test test/scripts/doc-health.test.mjs`: 12 tests, 12 pass, 0 fail.

## Not done / notes

- No decision-history entry was added to the packaging spec; the phase asked for header and body text only.
- Section 3.1's retained-source rules (`FGCTL_VERSION`, launcher, RUL110) were not re-read in full; only the lines above
  were changed.
- The phase file's line numbers (153, 331, 584) were stale; the stale text was found by search instead.
