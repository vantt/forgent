# Phase 10 report: a renamed head and the questions it asked

Outcome: step 2. No store records that a new head role continues an old one, so nothing was built. Row `p-siwamt2owf` stays open.

## Step 1 search (what was checked)

- Question store: `Asker` (`packages/questions/rust/src/record.rs:59-75`) holds `session_id`, `handle`, `roles`, `persona`, `pane`, `machine`, fixed at ask time. No predecessor/continuation field.
- Identity session records (`docs/platform/identity/spec.md` §5; `packages/identity/rust/tests/directory.rs:342`): roles move between sessions (`--take`, `bind_agent_session`, rotation), but the role name itself never changes. Nothing maps old role name -> new role name.
- `session restore role` (`src/session-host/head-start.mjs:643,836`; `head-request-client.mjs:20`): re-registers the same persona/name after rotation. Not a rename.
- No head-rename verb exists; the 2026-12-04 rename was a new session under a new name, so no record exists.

Consequence: `may_close` (`usecase.rs:163`) cannot match the renamed head (different session id, no shared `head:` role), and `successor()` through `StoreAskers` (`apps/fgos/src/wiring/supervision.rs:1459`) names the successor from the old asker role.

## Options (each is a new mechanism, RUL104; owner question needed)

A. **Rename verb with an alias record** (recommended if renames recur). `fgos session rename-role <old> <new>` writes one record (old role -> new role) in the identity directory. `may_close` and `StoreAskers` resolve the asker role through it. Cost: new verb, new record shape, spec entry, tests in identity + questions + supervision; one more thing to keep in sync.
B. **Rewrite the asker on rename.** The rename verb rewrites open questions' asker roles in the store (append a re-asker event). Cost: a new event kind in an append-only store (L3), fold change; no lookup indirection afterwards.
C. **No mechanism; secretary/supervisor cancel.** `may_cancel` already lets `head:supervisor*` / `head:secretary*` close any question. Open questions of a renamed head are cancelled by them and re-asked under the new name. Cost: zero code; manual, and the answered-successor name for already-answered questions is lost. Fits if renames are rare (one in the record so far).

Default if the owner does not choose: C (renames are rare; nothing built).

Scope of the answer: only how open and answered questions of a renamed head are closed and named; does not touch rotation or `session restore role`.

## Files

No code or test changed.

Status: DONE
Summary: Step 1 found no continuation record; options A/B/C written, nothing built, row p-siwamt2owf stays open for the owner question.
