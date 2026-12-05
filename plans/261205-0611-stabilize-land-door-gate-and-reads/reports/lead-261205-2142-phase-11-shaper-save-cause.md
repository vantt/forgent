# Phase 11: why a confined shaper's round stayed uncommitted

## Cause

The save door works; the coding shaping skill never sent the shaper to it.

- `domains/coding/skills/fgos-coding-shaping/SKILL.md` (was line 61-62 and 121-122) said "Commit the discussion files"
  and named no door. A shaper reads that as a raw `git commit`. Its git dir is read-only, so the commit cannot succeed.
- `core/skills/fgos-shaping/SKILL.md:58-62` already says `fgos session save <path> --message` per round and
  `fgos land --branch discussion/<dir>` once.
- Door path (read, not run; this sandbox has no head request socket): `bin/fgos.mjs:3252` sends `session save` over
  the socket; `head_request.rs:1638` routes `SAVE_VERB` to `save_paths` (`:1099`), which checks linked worktree and
  grant and commits through `save_commit`. Shaper row (`head-permissions.v1.json:67-78`) allows `session save`
  (native) and `land` (node), writes `plans/discussions`. Nothing in that path needs a git-dir write by the caller.
- Not proved: whether the shaper of `ds-mjoeii6rtx-workflow-chaining` called `session save` and it failed, or ran raw
  git. No ticket or handoff records it. Skill wording is the only defect found.

## Evidence

- Real-git proof: `cargo test -p fgos session_write_publish` passes 2 tests, including the new one: a new
  `plans/discussions/topic/DISCUSSION.md` in a `discussion/topic` worktree is saved by two rounds, leaving a clean
  tree, two commits ahead of main, main unmoved.
- Raw `git commit` probe, captured by the lead from a confined head shell on this worktree: `git commit` answered
  `fatal: Unable to create '/home/vantt/projects/forgent/.git/worktrees/261205-0611-stabilize-land-door-gate-and-reads-p11/index.lock': Read-only file system`,
  and HEAD stayed unchanged.
- Land of the saved branch: the same owning proof now also lands `discussion/topic` through `fgos_supervision::land::land`
  (the entry `fgos land --branch` calls) against a bare origin with a passing gate, and main then holds
  `plans/discussions/topic/DISCUSSION.md` with both rounds. No new dependency was needed. The socket transport of
  `fgos land --branch` itself is not exercised by this proof.

## Change

- `domains/coding/skills/fgos-coding-shaping/SKILL.md`: both commit lines now point at the `fgos-shaping` round-save
  and land rule and say never raw `git commit`.
- Owning proof extended in `apps/fgos/src/wiring/session_write_publish.rs`.
- No grant, sandbox git-dir write or `protectedConfigPaths` change. The host does not print the raw-git refusal (git
  does), so there is no host text to reword.

## Not done

- Rendered skills regenerated with `node scripts/build-skill-wrappers.mjs`; only the two `fgos-coding-shaping`
  renders changed, and `node --test test/setup/skill-wrappers.test.mjs` passes (46/46).
- `cargo test -p fgos-run-supervisor` not needed: `head_request.rs` unchanged.
