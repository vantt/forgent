# Phase 11: A confined shaper saves each round and lands its discussion through its own door

Capability: `code:implement`. Row: `p-xfesr7xwgr`.

## Facts

- The shaper of `ds-mjoeii6rtx-workflow-chaining` left round 3 uncommitted for about 3 hours: git refused the commit
  because the worktree's git dir is read-only in its sandbox. lead:SUPERVISOR committed it by hand (`5d3ad62405`).
  Rounds 1 and 2 (`a1e870203d`, `fc9fed5870`) did commit.
- A door for this already exists. `fgos session save <path>... --message <text>` is the confined shaper's commit:
  the Node client sends it over the head request socket (`bin/fgos.mjs:3252`), the run supervisor commits the given
  paths on the worktree branch (`SAVE_VERB`, `packages/run-supervisor/rust/src/head_request.rs:87`, `:278`, `:1634`),
  and its owning proof on real git is in `apps/fgos/src/wiring/session_write_publish.rs:623`. The shaper persona
  allows `session save` and `land` (`packages/session-host/contracts/head-permissions.v1.json`, row `shaper`).
- The two shaping skills disagree. `core/skills/fgos-shaping/SKILL.md:58-62` says to end each round with
  `fgos session save`. `domains/coding/skills/fgos-coding-shaping/SKILL.md:61-62` and `:121-122` say "commit the
  discussion files" and name no door, which reads as a raw `git commit`, and that fails in the sandbox.
- No head ticket for `shaper-workflow-chaining` exists under `.fgos/runtime/head-tickets/`, and the shaper's
  handoff files do not mention the failure. Whether the shaper called `session save` and it failed, or ran raw git,
  is not proved yet.

## Steps

1. Prove the cause before changing anything. From a confined shaper worktree of a scratch discussion (or the owning
   proof's fixture), run the round commit both ways: `fgos session save <path> --message <m>` and a raw `git commit`.
   Then run `fgos land --branch discussion/<dir>` through the socket. Record in the phase report which call fails,
   with its exact refusal text, file and line.
2. Fix at the cause, in one door:
   - If `session save` or `land` fails from the sandbox, fix the host side of that verb so it commits or lands the
     granted paths of the caller's own linked worktree. Never make the git dir writable inside the sandbox.
   - If only raw `git commit` fails, the door works. Rewrite the coding shaping skill's two commit lines to point at
     the core skill's `fgos session save` and `fgos land --branch discussion/<dir>` rules (point to them, do not copy
     them), and make the raw-git refusal a shaper meets name `fgos session save` where the host prints that refusal.
     Regenerate the rendered skills with `npm run build:skills`; never edit `.agents/skills/` or `plugins/fgOS/skills/`
     by hand.
3. Extend the owning proof in `apps/fgos/src/wiring/session_write_publish.rs` rather than adding a new test file: a
   confined shaper's round in a discussion worktree is committed by `session save` and its branch lands with no other
   step. If step 1 found a failing case, that case is the new assertion.

**Stop and ask** (one decision question through the supervisor) if the fix needs a new grant, a sandbox read or
write of a git dir, or a `protectedConfigPaths` key. Those are beyond the rule.

## Verify

- `cargo test -p fgos` for the owning proof (`session_write_publish`), and `cargo test -p fgos-run-supervisor` if
  `head_request.rs` changed.
- If skills changed: `npm run build:skills`, then the skill render drift check that `npm test` runs is clean.
