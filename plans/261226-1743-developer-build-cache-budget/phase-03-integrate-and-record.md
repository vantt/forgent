# Phase 3: Integrate and record

Capability: `code:implement`. Runs on the plan branch with phases 1 and 2 merged.

## Inputs

`plan.md`, the merged code, `changelog.d/README.md`, and in `docs/platform/packaging-distribution/spec.md` the paragraphs
"Closed-lane cargo targets" and "The machine daemon".

## Files

The footprint of phase 3 in `plan.md`.

## Steps

1. In the spec, extend "Closed-lane cargo targets" with the developer cache: which directory it is, that fgOS never marks
   it, what it must hold, the key and what 0 means. Extend "One project entry per project" with the carried variable.
   In
   `docs/platform/supervision/spec.md`, "Disk sweep of the keeper run", add this cache to those that raise an event, with
   when it does. Follow the documentation write door.
2. Write the changelog fragment (`- Added:`). It says the key is off by default and that, once it is set,
   `fgos doctor --fix` run in the shell that sets the variable lets the background cleanup see it.
3. Regenerate, commit, and run the pre-land verify of the coding doctrine.
4. Land the plan branch.
5. Write the closing report with the live proof below as one named follow-up, owner `secretary`, and ask the secretary to
   open its backlog row, due 24 hours after the release with this change is active on fg-server.

## Live proof

On fg-server, after that release is active:

1. Read the cache size with `du -sh` on the directory `CARGO_TARGET_DIR` names, and check that it holds `CACHEDIR.TAG` and
   `.rustc_info.json`. If the tag is missing, fgOS leaves the cache alone by design: tell the owner instead of adding it.
2. The supervisor sets the budget with the host step in `plan.md`.
3. After step 2, the owner runs `fgos doctor --fix --only machine-daemon` once in their own terminal, where the variable
   is set. If the variable is no longer set there, the cache no longer grows: record that and close the proof.
4. After a day of normal work, read the size again. Pass: at most 60 GiB, or over it only while a process uses the cache
   and back under it after a later keeper run. Record both sizes.

## Verify

`fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`.

## Rollback

Revert the merge; see "Risks and rollback" in `plan.md`.
