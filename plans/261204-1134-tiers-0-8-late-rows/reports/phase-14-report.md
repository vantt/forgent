# Phase 14 report: citation-drift land gate

Status: DONE_WITH_CONCERNS

## What changed
`.fgos/config.yaml` `land.gates` gained exactly one entry, placed after the plan contract check, with an `@fgos:why`
naming p-gfdhojihyf and q-bazhsottln (option A):

    - run: node scripts/check-decision-citation-drift.mjs
      when: [plans/backlog/**, docs/**]

Diff against `git show HEAD:.fgos/config.yaml` is exactly those 6 added lines; every other byte is kept. The file
parses as YAML and lists the five gates in the intended order.

## Timing (five runs, phase worktree)
0.575 s, 0.593 s, 0.646 s, 0.685 s, 0.972 s. Median 0.646 s, slowest 0.972 s.

## Refusal
On a scratch copy of HEAD (outside the repo), the command exits 1 naming the finding:
`plans/backlog/p-ldv3buicjb-...:13: cites D-local id D34 outside its own CONTEXT.md (decision 0017 -- inline the content, delete the id)`.
This is an existing row in HEAD, so the refusal was shown on the real tree rather than a synthetic row.

## Concerns
1. **The phase tree does not exit 0.** The Verify step expects `node scripts/check-decision-citation-drift.mjs` to exit 0,
   but HEAD already carries one finding (row p-ldv3buicjb line 13, citing D34). Once the gate lands, every land that
   touches `plans/backlog/**` or `docs/**` fails until that row is glossed. The row is outside this phase's write scope;
   someone must fix it (inline the D34 content) before or with the land.
2. **`.fgos/config.yaml` is absent from the worktree and marked skip-worktree** in the index (`git ls-files -v` shows `S`).
   I recreated it from HEAD and applied the edit, but git will not see the change while the bit is set, and I could not
   clear it (`git update-index --no-skip-worktree` failed: index.lock on a read-only file system). The runner must clear
   the bit or apply the 6-line diff to the tracked file itself.
3. `fgos config show land` was not run (a cold Rust build takes minutes); YAML parse was checked instead.
