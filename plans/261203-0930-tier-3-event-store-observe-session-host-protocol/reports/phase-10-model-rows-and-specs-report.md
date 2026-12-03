# Phase 10 report: tier-3 model rows and specs

## Done
- Model rows (commit 22ca47b14f): held exceptions of `config.mjs`, `consumers.mjs`, `seal-coalescing.mjs` and the `head-grants.mjs` exception removed; questions, agent-context-engine, agent-start-context and session-host set `live`; tier-3 docs directories added to `paths`; `T3-event` names the seven components; the stale tier-3 "path prefix did not cover" notes dropped from `contracts.yaml`.
- Specs: the Implementation lines of questions, agent-context-engine, agent-start-context and event-store now match main; the event-store spec no longer cites the merged `work/es-cutover` branch or the removed `fgos events migrate`, and section 23.2 carries a status table with evidence or a backlog row per item. Session-host records that the herdr `send-text` capture over a draft was not possible. Observe and agent-protocol Implementation lines name nothing stale and are unchanged. Session-host's Implementation and Source lines name the rotation executor's home, `src/session-host/head-start.mjs`.
- Generated views re-rendered with `fgos authority render` (review finding): architecture map, component boundary, platform README, and the observe and system-overview shared-entity blocks. The observe owns line now says the case and snapshot journals are record kinds written through RecordDoor under `.fgos/observe/records/`.
- `head-grants.mjs` lost its held exception and falls to session-host's default `infra`. It is now a pure function of a table port, so a later model pass may class it `domain`; the observe owns line for friction (`.fgos/observe/friction/`) also looks stale, since friction writes through RecordDoor.

## Section 23.2 items left open (rows opened by the lead)
- p-ban7xykmtf: item 5, real-forge probe never run; needs the owner's forge.
- p-bjxsvxtrhk: items 6 and 7 name mechanisms removed in b6927cce91; rewrite or retire them (may need an owner decision, D-ADR0055).
- p-4cwsrjwf5f: item 8 part (b), CLI end to end at 1/10/20 sessions, unmeasured.
- p-ychq22hffn: items 9 and 10, windows-x64 addon and APFS/NTFS/WSL2 power loss unmeasured.
- Item 13 closes with this plan's phase 11 full gate.

## Verify
- `node --test test/scripts/doc-health.test.mjs`: 12/12 pass on the spec edits (lead, 2026-12-03).
- `node --test test/architecture.test.mjs` with `FGOS_HOST_BIN` set: 101/102 pass; the one failure (A4 step-literal guard) is `git-addon-not-shipped` in a linked worktree, environmental and outside this phase's files.
- An earlier unit (ticket c-32889-1796296458478) failed with `infra-exec-failed` after writing the spec edits but no report; the lead checked every path it cited and reran the edits as this unit.
