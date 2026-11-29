# Phase 7: Head skills, integration and live check

Serves D1 and acceptance criteria 6, 7, 8 (live part), plus the integration gate. Capability: `code:implement`
for the skills, `code:test` for the gate and the live check.

## Inputs

- Discussion §6 shape item 5 and criterion 6.
- `core/skills/fgos-supervisor/`, `core/skills/fgos-lead/`, `core/skills/fgos-secretary/`, `core/skills/fgos-shaping/`
  (sources; the generated surfaces are rebuilt at land).
- `changelog.d/README.md` (fragment scheme).
- Phase reports 2, 3, 4 and (if any) 6 under `reports/`.

## Files it may write

core/skills/fgos-supervisor/**, core/skills/fgos-lead/**, core/skills/fgos-secretary/**, core/skills/fgos-shaping/**,
changelog.d/261129-0800-confined-heads-locks.md, plans/261129-0800-confined-heads-locks/reports/.

## Steps

1. Skills: in each of the four skills add one line where lock refusals are handled: `lock-busy` means the request
   is waiting on its ticket, read it with `fgos request result`; `lock-unavailable` means raise
   `fgos supervisor raise --kind coordination-help` with the reason; neither is ever an owner question. Remove any
   line that sends a lock refusal to the owner.
2. Changelog fragment: the two codes, the ticket wait for busy lock verbs, read verbs that no longer write.
3. Integrate: merge the phase branches into one integration worktree; run `fgos release check --worktree <path>`
   (host step, lead). Green, then land.
4. Live check, after the supervisor activates the release (host steps): from a fresh probe lead head,
   (a) a write against a held merge slot (the supervisor lands the scratch slot-holder file at the same time)
   replies with a ticket and the ticket settles `done`;
   (b) `fgos questions` and `fgos questions show <id>` with the cage's read-only `.fgos` print no warning and write
   nothing;
   (c) a plain `fgos slots` reaches the window with no `--dir`, and `fgos supervisor raise` and
   `fgos friction record` are accepted.
   From a fresh probe secretary head: (d) `fgos questions answer` on a probe question records, and `fgos answer`
   writes nothing inside the cage.
5. Write `reports/live-check.md` with each command, ticket id and result. Close backlog rows p-btxvtb34u3,
   p-mqflawmhp6, p-5a6z5fuoq2, p-dbh2oykqk5 through the secretary with that evidence.

## Verify

```bash
npm run build:skills && git diff --exit-code -- .agents/skills plugins/fgOS/skills .claude/skills
fgos release check --worktree <integration worktree>
```

Pass: no diff after the build, the release check green, and `reports/live-check.md` shows all four checks passing.

## Rollback

Revert the plan's land commits on main and run `fgos release run` to activate the reverted tree.
